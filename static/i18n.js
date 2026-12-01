// InnoForge shared i18n system
const I18N_COMMON = {
  zh: {
    'cad.draw': 'FreeCAD 绘图',
    'cad.drawing': 'FreeCAD 绘图',
    'cad.checking': '正在检查 FreeCAD…',
    'cad.notDetected': '未检测到 FreeCAD，可点击「检测并启动」',
    'cad.checkTimeout': '检测超时，请点击「检测并启动」重试',
    'cad.starting': '正在启动 FreeCAD…',
    'cad.briefing': '正在整理完整绘图要求…',
    'cad.revision': '版本',
    'cad.preview': 'FreeCAD 模型预览',
    'cad.assumptions': '当前假设',
    'cad.valid': '形状校验通过',
    'cad.invalid': '形状需要检查',
    'cad.continue': '继续修改',
    'cad.fullscreen': '全屏查看',
    'cad.close': '关闭',
    'cad.unavailable': 'FreeCAD 暂不可用',
    'cad.textContinues': '文字对话仍可继续。',
    'cad.retry': '重试',
    'cad.failed': '绘图失败',
    'cad.continuePrompt': '继续修改上一个模型：',
    'cad.settingsTitle': 'FreeCAD 可视化绘图',
    'cad.settingsHint': '使用本机 AionCAD 桥自动启动 FreeCAD，并把模型预览直接返回到对话中。无需 Docker 或独立沙箱。',
    'cad.detectStart': '检测并启动',
    'agent.desc': '检索结果 0 命中时由 AI 改写重试；有结果时由 AI 重排并给出推荐理由。关闭后检索行为与旧版完全一致。LLM 编排调用共享每日预算。',
    'agent.rerankLabel': '启用 AI 重排（结果按 AI 相关性分排序，评分下方附推荐理由）',
    'agent.budgetLabel': 'LLM 编排每日预算（改写+重排合计，1-10000）',
    'agent.save': '保存',
    'agent.saved': 'AI 搜索编排设置已保存',
    'agent.saveFailed': '保存失败',
    'agent.budgetInvalid': '日预算须为 1-10000 的整数',
    'cad.workspaceLabel': 'AionCAD 工作目录',
    'cad.workspacePlaceholder': '例如 D:\\tools\\aioncad',
    'cad.workspaceHint': '请选择包含 bootstrap_bridge.ps1 的 AionCAD 目录。留空时仅连接已运行的兼容桥。',
    'cad.autoStart': '绘图时自动启动 FreeCAD',
    'cad.autoStartHint': '关闭后，绘图不会启动本机程序；可在此页手动“检测并启动”。',
    'cad.saveSettings': '保存 FreeCAD 设置',
    'cad.saving': '正在保存 FreeCAD 设置…',
    'cad.saved': 'FreeCAD 设置已保存',
    'cad.status.ready': 'FreeCAD 已就绪',
    'cad.status.starting': 'FreeCAD 正在启动',
    'cad.status.unavailable': 'FreeCAD 暂不可用',
    'cad.status.unsupported': '当前平台不支持自动启动 FreeCAD',
    'cad.settingsError.workspace_too_long': 'AionCAD 目录路径过长',
    'cad.settingsError.workspace_not_absolute': '请输入 AionCAD 的绝对路径',
    'cad.settingsError.workspace_not_found': '找不到该 AionCAD 目录',
    'cad.settingsError.workspace_invalid': '该目录不包含 bootstrap_bridge.ps1',
    'cad.settingsError.save_failed': '保存 FreeCAD 设置失败，请稍后重试',
    'cad.error.invalid_request': '绘图说明或上下文无效',
    'cad.error.parent_read_failed': '无法读取要继续修改的版本',
    'cad.error.parent_not_found': '要继续修改的版本不存在',
    'cad.error.parent_context_mismatch': '该版本不属于当前对话',
    'cad.error.freecad_unavailable': 'FreeCAD 暂时无法启动，文字对话仍可继续',
    'cad.error.draw_failed': 'FreeCAD 暂时无法完成绘图，文字对话仍可继续',
    'cad.error.save_failed': '无法保存 FreeCAD 版本',
    'cad.error.history_failed': '无法读取 FreeCAD 历史',
    'cad.error.step_unavailable': '该版本没有 STEP 文件',
    'cad.error.invalid_format': '不支持该下载格式',
    'cad.error.artifact_read_failed': '无法读取 FreeCAD 版本',
    'cad.error.artifact_not_found': 'FreeCAD 版本不存在',
    'cad.error.invalid_path': 'FreeCAD 产物路径无效',
    'cad.error.root_unavailable': 'FreeCAD 产物目录不可用',
    'cad.error.file_not_found': 'FreeCAD 产物文件不存在',
    'cad.error.response_failed': '无法返回 FreeCAD 产物文件',
    'nav.home': '创研台',
    'nav.search': '技术调研',
    'nav.idea': '创新推演',
    'nav.compare': '方案对比',
    'nav.oar': 'OA答复',
    'nav.ai': 'AI 助手',
    'nav.settings': '设置',
    'sidebar.brandSub': '创研台',
    'sidebar.nav': '导航',
    'sidebar.specialists': '专家角色',
    'sidebar.lang': '语言',
    'nav.patentCoach': '专利代理师',
    'nav.academicCoach': '学术论文助手',
    'nav.tip.home': '输入技术想法，启动对话梳理、快速推演或深度推演',
    'nav.tip.idea': '四元组拆解、6 维物理机理深度推演与仿真/BOM/论文交付包',
    'nav.tip.search': '专利 + 学术论文全域混搜、IPC 锚定降噪与 CRAAP 互证',
    'nav.tip.compare': '本申请与多份对比文件逐项比对、三步法创造性与侵权评估',
    'nav.tip.oar': '官方 OA 答复、提交前魔鬼预审与期刊审稿逐条 Rebuttal',
    'nav.tip.ai': '通用研发 AI 对话与多模态附件解读',
    'nav.tip.settings': '配置 AI 服务商、检索密钥、模型路由与本地热备份',
    'nav.tip.patentCoach': '高质量防写窄撰写辅导、FTO 规避与权要梯度布局',
    'nav.tip.academicCoach': '真实 DOI 文献综述、实验设计与防破新颖性时序锁',
    // AI page
    'ai.title': 'AI 助手',
    'ai.hint': '可以问我技术相关的问题：可行性分析、方案比较、专利解读、技术路线等。',
    'ai.placeholder': '输入你的问题...',
    'ai.send': '发送',
    'ai.thinking': '思考中...',
    'ai.fail': '请求失败',
    'ai.webSearch': '联网搜索',
    'ai.searching': '正在联网搜索...',
    'ai.retry': '🔄 重试',
    'ai.stop': '■ 停止',
    'ai.viewImage': '[图片]',
    'ai.quote': '引用',
    'ai.exportConclusions': '📝 导出结论',
    'ai.exporting': '导出中...',
    'ai.loadMore': '加载更多消息',
    // Compare page
    'compare.title': '方案对比',
    'compare.patent1': '专利1（ID 或专利号）',
    'compare.patent2': '专利2（ID 或专利号）',
    'compare.placeholder1': '输入专利 ID 或专利号',
    'compare.placeholder2': '输入专利 ID 或专利号',
    'compare.btn': '开始对比分析',
    'compare.analyzing': 'AI 正在对比分析中，请稍候...',
    'compare.result': '对比分析结果',
    'compare.fail': '分析失败',
    'compare.alert': '请输入两个专利的 ID 或专利号',
    'compare.stop': '■ 停止',
    'compare.exportConclusions': '📝 导出结论',
    'compare.exporting': '导出中...',
    // Idea page
    'idea.title': '创新推演',
    'idea.hint': '输入你的技术想法，AI 会多角度分析并检索相关专利文献，生成可行性报告。',
    'idea.titleLabel': '想法标题',
    'idea.titlePlaceholder': '用一句话概括你的想法...',
    'idea.descLabel': '详细描述',
    'idea.descPlaceholder': '详细描述你的想法，包括技术方案、应用场景、解决的问题等...',
    'idea.submit': '提交并分析',
    'idea.clear': '清空',
    'idea.analyzing': '分析中...',
    'idea.done': '分析完成',
    'idea.timeout': '分析超时（超过 3 分钟）。请检查 AI 服务是否正常运行，或在设置页面更换 AI 服务。',
    'idea.step1': '1. 搜索网络相关技术信息',
    'idea.step2': '2. 检索全球技术文献库',
    'idea.step3': '3. 搜索本地已收录文献',
    'idea.step4': '4. AI 深度分析（可能需要 60-90 秒）',
    'idea.submitting': '正在提交...',
    'idea.webResults': '网络调研结果',
    'idea.patentResults': '相关技术文献',
    'idea.history': '历史记录',
    'idea.historyEmpty': '提交想法后这里会显示历史记录',
    'idea.scoreHigh': '高度原创',
    'idea.scoreMid': '有一定新颖性',
    'idea.scoreLow': '已有较多类似方案',
    'idea.alertTitle': '请输入想法标题',
    'idea.alertDesc': '请输入详细描述',
    'idea.serverError': '服务器错误',
    'idea.submitFail': '提交失败',
    'idea.analyzeFail': '分析失败',
    'idea.analyzeError': '分析服务错误',
    'idea.discussTitle': '💬 继续讨论',
    'idea.generateSummary': '📋 生成总结',
    'idea.chatPlaceholder': '继续深入讨论这个方案...',
    'idea.send': '发送',
    'idea.stop': '■ 停止',
    'idea.chatDepth': '讨论深度：',
    'idea.depthShallow': '浅度（探索）',
    'idea.depthMedium': '中度（收敛）',
    'idea.depthDeep': '深度（苏格拉底）',
    'idea.exportConclusions': '📝 导出结论','idea.exportConversation': '📥 导出对话',
    'idea.unsupportedChatFile': '讨论附件只支持纯文本文档（.txt/.md/.csv/.json/.xml/.yaml 等）和图片文件，不支持 PDF/DOCX。',
    'idea.fileReadFailed': '读取文件失败：{name}，请确认后重新添加。',
    'idea.imageTooLarge': '图片文件 {name} 超过 10MB 限制',
    'idea.textFileTooLarge': '文本文档 {name} 超过 200KB 限制，请精简内容后再试。',
    // Patent detail
    'detail.analyze': 'AI 智能分析',
    'detail.analyzing': 'AI 正在分析...',
    'detail.result': 'AI 分析结果',
    'detail.fail': '分析失败',
    'detail.tabAbstract': '摘要',
    'detail.tabClaims': '权利要求',
    'detail.tabDesc': '说明书',
    'detail.tabAiChat': 'AI 问答',
    'detail.tabCitations': '引文与同族',
    'detail.refreshCitations': '刷新引文图谱',
    'detail.legalStatusSave': '保存状态',
    'detail.chatPlaceholder': '问我关于这个专利的任何问题...',
    'detail.send': '发送',
    'detail.stop': '■ 停止',
    'detail.exportConclusions': '📝 导出结论',
    'detail.exporting': '导出中...',
    'detail.upload': '上传多份对比文献（专利 / 期刊论文 / 技术方案）',
    'detail.uploadHint': '支持同时上传 1–5 份自定义对比文件（不限于专利：支持期刊学术论文 PDF、Word 交底书、TXT/Markdown、图片图纸混合对比）',
    'detail.uploadBtn': '开始对比',
    'detail.similar': '相似专利推荐',
    'detail.similarLoading': '加载中...',
    'detail.similarNone': '暂无相似专利',
    'detail.similarFail': '加载失败',
    'detail.enriching': '正在从 Google Patents 获取完整专利信息...',
    'detail.enrichDone': '已获取完整专利信息（权利要求、说明书等）',
    'detail.enrichFail': '获取详情失败',
    'detail.selectFile': '请选择文件',
    'detail.uploadAnalyzing': '分析中...',
    // Search page
    'search.title': '技术调研',
    'search.placeholder': '输入关键词、专利号、发明人或申请人',
    'mode.local': '本地检索',
    'mode.online': '在线搜索',
    'mode.omni': '🌐 AI 全域混搜',
    'mode.academic': '🎓 学术论文',
    'region.auto': '自动',
    'region.cn': '中国',
    'region.intl': '国际',
    'type.auto': '智能识别',
    'type.inventor': '发明人',
    'type.applicant': '申请人',
    'type.patentNumber': '专利号',
    'type.keyword': '关键词',
    'country.all': '全部国家',
    'sort.relevance': '相关度',
    'sort.new': '最新优先',
    'sort.old': '最早优先',
    'btn.search': '搜索',
    'btn.stats': '统计分析',
    'btn.export': '导出',
    'history.title': '搜索历史',
    'history.clear': '清空',
    'stats.title': '统计分析',
    'alert.searchFail': '搜索失败',
    // Settings
    'settings.title': '系统设置',
    'ai.costTitle': 'AI 使用统计（近30天）',
    'ai.totalCalls': '总调用次数',
    'ai.totalInputTokens': '输入 Token',
    'ai.totalOutputTokens': '输出 Token',
    'ai.totalCost': '估算花费',
    // EPO OPS 凭证配置位（MA5a）
    'settings.epoTitle': '🌐 EPO OPS 搜索配置（欧洲专利局开放数据）',
    'settings.epoHint': '配置 EPO OPS 凭证后，在线检索会自动把 EPO 数据源加入链路；Key 与 Secret 需成对配置才会生效。未配置时自动回退本地数据库。',
    'settings.epoRegister': '注册地址',
    'settings.epoKeyLabel': 'EPO OPS Consumer Key',
    'settings.epoKeyPlaceholder': '输入 EPO OPS Consumer Key',
    'settings.epoKeyHint': '密码框回显（点右侧眼睛可查看）；保存后接口仅返回脱敏掩码。',
    'settings.epoSecretLabel': 'EPO OPS Consumer Secret',
    'settings.epoSecretPlaceholder': '输入 EPO OPS Consumer Secret',
    'settings.epoSecretHint': '密码框回显；保存后接口仅返回脱敏掩码。',
    'settings.epoSave': '保存 EPO OPS 凭证',
    'settings.epoTestBtn': '🔌 测试 EPO 连通性',
    'settings.epoTesting': '⏳ 正在向欧专局请求 Token 并试查公开专利...',
    'settings.epoPairHint': '需成对配置 Consumer Key 与 Consumer Secret 才会生效',
    'settings.epoSaved': 'EPO OPS 凭证已保存',
    'settings.epoSaveFail': 'EPO OPS 凭证保存失败',
    'settings.bochaTitle': '🇨🇳 国内直连检索源（博查 Web Search BYOK）',
    'settings.bochaHint': '可选配置，未填时不发请求。填后可在国内无 VPN 环境下直连检索最新中文专利线索与技术资料，自动接入在线回退与 AI 全域混搜。',
    'settings.bochaRegister': '获取 API Key',
    'settings.bochaKeyLabel': '博查 API Key',
    'settings.bochaKeyPlaceholder': '输入博查开放平台 API Key（sk-...）',
    'settings.bochaKeyHint': '仅保存在本机数据库，脱敏回显，绝不回传明文。',
    'settings.bochaSave': '保存博查 Key',
    'settings.bochaSaved': '博查 API Key 已保存',
    'settings.bochaSaveFail': '博查 API Key 保存失败',
    'settings.bochaStatusOn': '✅ 博查国内直连源已配置',
    'settings.bochaStatusOff': '未配置博查国内直连源',
    'settings.epoNetworkFail': 'EPO OPS 凭证请求失败',
    'settings.epoStatusOn': '✅ EPO OPS 已配置（在线检索已启用）',
    'settings.epoStatusHalf': '⚠️ EPO OPS 只配置了一半，需成对配置才生效',
    'settings.epoStatusOff': 'ℹ️ EPO OPS 未配置',
    // OA Response page
    'oar.title': 'OA答复分析',
    'oar.typeLabel': '答复类型',
    'oar.typeFirstExam': '一审/二审答复',
    'oar.typeAbnormal': '非正常申请答复',
    'oar.typeRejectReview': '驳回后复审',
    'oar.typeSecondRejection': '二审驳回答复',
    'oar.typeReexaminationRequest': '复审请求书',
    'oar.typeReexaminationDecision': '复审决定答复',
    'oar.typeAdminLawsuit': '行政诉讼',
    'oar.typePreFilingDevil': '😈 提交前魔鬼预审',
    'oar.typePeerReviewRebuttal': '🎓 学术审稿返修 Rebuttal',
    'oar.errorHint': '请检查 AI 服务商配置：',
    'oar.errorHintLink': '前往设置页',
    'oar.myPatent': '我的专利（本申请）',
    'oar.myPatentPlaceholder': '输入专利号或内部 ID',
    'oar.lookup': '查库',
    'oar.lookupFail': '本地库中未找到该专利',
    'oar.oaLabel': '审查意见通知书',
    'oar.oaPlaceholder': '请粘贴审查意见全文或上传文件',
    'oar.refLabel': '对比文献',
    'oar.refPlaceholder': '对比文献 {n} — 专利号或 ID',
    'oar.addRef': '添加对比文献',
    'oar.btnAnalyze': '开始分析',
    'oar.analyzing': '正在分析...',
    'oar.analyzingHint': 'AI 正在分析，请耐心等待 1-3 分钟',
    'oar.result': '分析结果',
    'oar.fail': '分析失败',
    'oar.alertPatent': '请填写我的专利或上传文件',
    'oar.alertOA': '请上传或粘贴审查意见通知书',
    "oa.refs.autoFetch": "自动获取对比文献",
    "oa.refs.fetching": "正在获取对比文献全文...",
    "oa.refs.fetchSuccess": "成功获取 {count} 篇",
    "oa.refs.fetchFail": "获取失败，请手动上传",
    "oa.refs.notFound": "未找到全文",
    "oa.mechanism.title": "技术机制深度对比",
    "oa.mechanism.domain": "技术领域",
    "oa.mechanism.principle": "工作原理",
    "oa.mechanism.motivation": "结合动机",
    "oa.mechanism.synergy": "协同效应",
    "oa.panel.btn": "多角色会诊",
    "oa.panel.loading": "4角色会诊中...",
    "oa.panel.fail": "会诊失败",
    "oa.preview.btn": "模拟审查员预判",
    "oa.preview.loading": "审查员预判中...",
    "oa.preview.needResponse": "请先生成答复文本",
    "oa.defense.btn": "对方视角防御",
    "oa.defense.loading": "防御分析中...",
    "oa.adversarial.title": "多轮对抗推演",
    "oa.adversarial.rounds": "对抗轮数",
    "oa.adversarial.focus": "焦点问题",
    "oa.adversarial.start": "多轮对抗推演",
    "oa.adversarial.progress": "推演中...",
    "oa.adversarial.examiner": "审查员质疑",
    "oa.adversarial.agent": "代理师回应",
    "oa.adversarial.confidence": "信心度",
    "oa.adversarial.final": "终稿答复书",
    "oa.adversarial.weakPoints": "残留风险点",
    "oa.adversarial.converged": "已收敛",
    "oa.adversarial.notConverged": "未完全收敛",
    "oa.adversarial.severity.high": "严重",
    "oa.adversarial.severity.medium": "中等",
    "oa.adversarial.severity.low": "轻微",
    "oa.adversarial.copy": "复制终稿",
    "oa.adversarial.export": "导出",
    "oa.strategy.btn": "智能推荐策略",
    "oa.strategy.loading": "策略推荐中...",
    "oa.strategy.probability": "成功概率",
    "oa.strategy.priority": "优先级",
    "oa.strategy.reason": "推荐理由",
    "oa.strategy.notRecommended": "不推荐",
    "oa.strategy.select": "采用此策略",
    "oa.strategy.selected": "已选择",
    "oa.strategy.noStrategy": "未找到策略",
    "oa.quality.btn": "质量评估",
    "oa.quality.loading": "评分中...",
    "oa.quality.title": "答复质量评估",
    "oa.quality.total": "总分",
    "oa.quality.grade": "等级",
    "oa.quality.logic": "逻辑严密性",
    "oa.quality.evidence": "证据引用",
    "oa.quality.distinction": "区别特征论证",
    "oa.quality.modification": "修改合理性",
    "oa.quality.tone": "措辞专业度",
    "oa.quality.completeness": "回复完整性",
    "oa.quality.weaknesses": "薄弱点",
    "oa.quality.suggestions": "改进建议",
    "oa.quality.detail": "评分说明",
    "oa.quality.notApplicable": "不适用维度",
    "oa.quality.noResponse": "请先生成答复文本",
    "oa.quality.scoreError": "评分失败",
    "oa.quality.parseFailed": "评分解析失败，无法提取数值评分",
    "oa.quality.outOfBoundsWarn": "分数超出预期范围",
    "oa.claimSim.title": "权利要求修改模拟器",
    "oa.claimSim.original": "原始权利要求",
    "oa.claimSim.modified": "修改后权利要求",
    "oa.claimSim.simulate": "模拟审查",
    "oa.claimSim.loading": "模拟审查中...",
    "oa.claimSim.support": "说明书支持",
    "oa.claimSim.novelty": "新颖性",
    "oa.claimSim.inventiveness": "创造性",
    "oa.claimSim.scope": "保护范围",
    "oa.claimSim.overall": "总体判断",
    "oa.claimSim.suggestions": "修改建议",
    "oa.claimSim.risk": "风险等级",
    "oa.claimSim.noModified": "请输入修改后的权利要求",
    "oa.diff.title": "一审-二审对比分析",
    "oa.diff.newReasons": "新增驳回理由",
    "oa.diff.overcome": "已克服问题",
    "oa.diff.refChange": "对比文件变化",
    "oa.diff.noHistory": "无历史 OA 记录",
    "oa.diff.loading": "正在加载历史对比...",
    "oa.diff.from": "第{n}轮",
    "oa.diff.to": "第{n}轮",
    "oa.diff.typeChange": "类型变化",
    "oa.diff.claimChange": "权利要求变化",
    "oa.diff.injectHistory": "已注入一审历史上下文",
    "oa.diff.onlyOne": "仅有一轮 OA 记录，无法对比",
    "oa.deadline.reminder": "OA 答复到期提醒",
    "oa.deadline.urgent": "剩余 {days} 天",
    "oa.deadline.expired": "已逾期 {days} 天",
    "oa.workflow.timeline": "OA 时间线",
    "oa.workflow.round": "轮次",
    "oa.workflow.newRound": "新建轮次",
    "oa.workflow.result": "审查结果",
    "oa.workflow.pending": "待回复",
    "oa.workflow.accepted": "已授权",
    "oa.workflow.rejected": "已驳回",
    "oa.workflow.partial": "部分授权",
    "oa.workflow.strategy": "使用策略",
    "oa.workflow.compare": "轮次对比",
    "oa.workflow.noRounds": "暂无 OA 轮次记录",
    "oa.workflow.createRound": "创建新轮次",
    "oa.workflow.roundType": "OA 类型",
    "oa.workflow.oaDate": "发文日期",
    "oa.workflow.responseDate": "答复日期",
    "oa.workflow.qualityScore": "质量评分",
    "oa.workflow.notes": "备注",
    "oa.workflow.saveResult": "保存结果",
    "oa.workflow.loading": "加载时间线...",
    "oa.workflow.empty": "该专利尚无 OA 流程记录",
    "oa.workflow.totalRounds": "共 {n} 轮",
    "oa.workflow.completed": "已完成 {n} 轮",
    "oa.workflow.viewDetail": "查看详情",
    "oa.evidence.btn": "自动收集证据",
    "oa.evidence.title": "证据中心",
    "oa.evidence.specSupport": "说明书支持",
    "oa.evidence.distinction": "区别点",
    "oa.evidence.techEffect": "技术效果",
    "oa.evidence.priorArt": "现有技术缺陷",
    "oa.evidence.experimental": "实验数据",
    "oa.evidence.relevance": "相关性",
    "oa.evidence.useInResponse": "用于答复",
    "oa.evidence.summary": "证据统计",
    "oa.evidence.loading": "证据收集中...",
    "oa.evidence.empty": "暂无证据，请点击「自动收集证据」",
    "oa.evidence.total": "共 {n} 条证据",
    "oa.evidence.avgRelevance": "平均相关性",
    "oa.evidence.inserted": "已插入答复上下文",
    "oa.evidence.noData": "请先填写专利文本和OA文本",
    'oar.alertEmptyContent': '内容不能为空',
    'oar.copy': '📋 复制全文',
    'oar.export': '📥 导出 Markdown',
    'oar.discussTitle': '💬 AI 讨论 — 基于当前 OA 上下文',
    'oar.discussHint': '已加载 OA 答复上下文，请提出你的问题。',
    'oar.discussBtn': '💬 AI 讨论',
    'oar.discussInput': '输入你的问题...',
    'oar.send': '发送',
    'oar.stop': '■ 停止',
    'oar.exportConclusions': '📝 AI 总结结论',
    'oar.exportTranscript': '📥 导出完整讨论记录',
    'oar.exporting': '导出中...',
    'oar.exportFail': '没有足够的讨论内容',
    'oar.discussHistoryTitle': '历史讨论',
    'oar.discussHistoryDesc': '选择历史讨论继续，或开始新讨论',
    'oar.discussHistoryEmpty': '暂无历史讨论记录',
    'oar.discussHistoryContinue': '继续',
    'oar.discussHistoryNew': '新讨论',
    'oar.discussRecovered': '已从历史恢复讨论',
    'oar.discussImport': '导入',
    'oar.discussImportTitle': '导入讨论记录',
    'oar.discussImportDesc': '粘贴已有的讨论内容（纯文本即可），将保存为一条历史讨论',
    'oar.discussImportPlaceholder': '在此粘贴讨论文本...',
    'oar.discussImportConfirm': '导入',
    'oar.discussSession': '讨论会话',
    'oar.discussSessionDate': '创建时间',
    'oar.discussSessionMsgs': '消息数',
    'oar.transcriptTitle': 'OA 完整讨论记录',
    'oar.transcriptNotice': '以下为原始讨论记录，未经 AI 二次改写。',
    'oar.transcriptGeneratedAt': '导出时间',
    'oar.transcriptContext': '起始讨论上下文',
    'oar.transcriptMessages': '讨论消息',
    'oar.transcriptTime': '时间',
    'oar.transcriptTimeUnknown': '未记录',
    'oar.transcriptRoleSystem': '系统上下文',
    'oar.transcriptRoleUser': '用户',
    'oar.transcriptRoleAssistant': 'AI 助手',
    'oar.depthLabel': '分析深度：',
    'oar.depthShallow': '快速概览',
    'oar.depthMedium': '标准分析',
    'oar.depthDeep': '深度穷追',
    'oar.pasteTitle': '粘贴文本',
    'oar.pasteTitlePlaceholder': '文档标题',
    'oar.pasteContentPlaceholder': '在此粘贴文本内容...',
    'oar.pasteOATitle': '粘贴审查意见通知书',
    'oar.pasteOADefaultTitle': '审查意见通知书',
    'oar.pasteRefTitle': '粘贴对比文献',
    'oar.pasteRefDefaultTitle': '对比文献',
    'oar.myPatentDefaultTitle': '我的专利',
    'oar.untitled': '未命名',
    'oar.historyLabel': '分析历史',
    'oar.amendTitle': '权利要求修改助手',
    'oar.amendBtn': '✏️ 修改权利要求',
    'oar.checkAmendments': '🔍 审查修改方案',
    'oar.amendHint': '修改后点击「审查修改方案」检查是否克服驳回理由',
    'oar.libTitle': '答复论据库（常用论点模板）',
    'oar.checklistTitle': '提交前自检清单',
    'oar.checklistProgress': '已完成',
    'oar.check1': '已逐条回应审查员的每项驳回理由',
    'oar.check2': '权利要求修改未超出原范围（A33）',
    'oar.check3': '意见陈述书中引用了对比文献的具体段落',
    'oar.check4': '修改方案具备创造性论述（A22.3）',
    'oar.check5': '已包含修改说明和替换页（如需要）',
    'oar.check6': '格式正确，可直接提交或转交代理师审查',
    'oar.argTitle': '论点看板',
    'oar.extractArgs': '萃取结论',
    'oar.extracting': '萃取中...',
    'oar.argConfirmed': '已确定',
    'oar.argPending': '待补充',
    'oar.argRisk': '有风险',
    'oar.argAdopt': '采纳',
    'oar.argReject': '否决',
    'oar.deadlineTitle': '答复期限',
    'oar.deadlineLabel': 'OA 发文日：',
    'oar.showDiff': '📊 对比差异',
    'oar.matrixTitle': '驳回理由映射表',
    'oar.section1': '第一部分：权利要求逐项解析',
    'oar.section2': '第二部分：审查员驳回逻辑逐条还原',
    'oar.section3': '第三部分：特征对比总表',
    'oar.section4': '第四部分：逐权利要求反驳论点',
    'oar.section5': '第五部分：意见陈述书草稿',
    'oar.section5Pending': '待讨论确认后生成',
    'oar.discussDesc': '对分析内容有疑问或修改意见？在此与 AI 讨论',
    'oar.discussReady': 'AI 分析已完成，请审阅。有任何疑问可以在此讨论。确认无误后点击下方按钮生成答复书。',
    'oar.discussPlaceholder': '输入讨论内容...',
    'oar.discussSend': '发送',
    'oar.discussYou': '你',
    'oar.btnGenerateResponse': '生成意见陈述书',
    'oar.btnGenerateReexam': '生成复审请求书',
    'oar.btnGenerateReexamReq': '生成复审请求书',
    'oar.btnGenerateReexamDecision': '生成复审决定答复',
    'oar.btnGenerateAdminLawsuit': '生成行政诉讼起诉状',
    'oar.section5Reexam': '第五部分：复审请求书草稿',
    'oar.section5ReexamDecision': '第五部分：复审决定答复草稿',
    'oar.section5AdminLawsuit': '第五部分：行政诉讼起诉状草稿',
    'oar.generateHintReexam': '确认分析无误后可生成正式复审请求书',
    'oar.generateHintReexamDecision': '确认分析无误后可生成正式复审决定答复',
    'oar.generateHintAdminLawsuit': '确认分析无误后可生成正式行政诉讼起诉状',
    'oar.generateHint': '确认分析无误后可生成正式答复书',
    'oar.generating': '生成中...',
    'oar.generated': '已生成',
    'oar.generationQualityError': '未生成可用的答复书正文。请检查 OA 原文是否可读，必要时粘贴或修正 OA 全文后重试。',
    'oar.analysisInfo': '分析结果分为 {n} 个部分，请逐部分审阅。确认分析准确后，参考意见陈述书草稿撰写正式答复。',
    'oar.exportResponse': '导出意见陈述书',
    'oar.noResponseDraft': '未找到意见陈述书草稿',
    'oar.responseDraftTitle': '意见陈述书',
    'oar.responseDraftApplicant': '申请人',
    'oar.responseDraftDate': '日期',
    'oar.responseDraftFilename': '意见陈述书',
    // Common utility
    'common.upload': '上传',
    'common.paste': '粘贴文本',
    'common.cancel': '取消',
    'common.confirm': '确定',
    'common.copied': '已复制',
    'common.thinking': '思考中...',
    'common.extracting': '正在提取文本...',
    'common.chars': '字',
    'common.viewOriginal': '查看原文',
    'common.remove': '移除',
    // Common
    'common.info.patent': '专利号',
    'common.info.applicant': '申请人',
    'common.info.inventor': '发明人',
    'common.info.filingDate': '申请日',
    'common.info.pubDate': '公开日',
    'common.info.grantDate': '授权日',
    'common.info.country': '国家/地区',
    'common.info.legalStatus': '法律状态',
    'common.info.basicInfo': '基本信息',
    'common.info.classification': '分类号',
    // issue #16: previously hardcoded English
    'idea.chatNotFound': '聊天区域未找到',
    'idea.pdfExtractFailed': 'PDF 提取失败',
    'idea.pdfUploadFailed': 'PDF 上传失败',
    'idea.conceptNameDescRequired': '概念名称和描述不能为空',
    'idea.deleteMemoryConfirm': '确定删除这条记忆？',
    'idea.deleteFailed': '删除失败',
    'idea.reportBomPack': '工程 BOM 交付包',
    'idea.exportBomXlsx': '导出 Excel BOM 包',
    'idea.controlProtoTitle': '🎛️ 控制原型与响应曲线',
    'idea.controlProtoBtn': '生成 ST 控制原型与仿真曲线',
    'idea.copyStCode': '复制 ST 代码',
    'idea.ftoTitle': '🛡️ 批量 FTO 侵权扫描与规避工作台',
    'idea.ftoRunBtn': '执行批量 FTO 扫描',
    'idea.exportProjectZip': '一键导出完整项目包 (.zip)',
    'idea.latexTplCtexart': '中文核心期刊 (ctexart)',
    'idea.latexTplIeee': 'IEEE 期刊 (IEEEtran)',
    'idea.exportPaperLatex': '导出论文 LaTeX 包 (.zip)',
    'idea.exportPaperDocx': '导出论文 Word (.docx)',
    'idea.claimTreeTitle': '🌳 权利要求树编辑器',
    'idea.claimAddBtn': '+ 新增权利要求',
    'idea.claimValidateBtn': '🩺 一键合规体检 (A26.4)',
    'idea.claimValidating': '正在体检...',
    'idea.claimNumberLabel': '权利要求序号',
    'idea.claimTypeLabel': '类型',
    'idea.claimTypeIndep': '独立权利要求',
    'idea.claimTypeDep': '从属权利要求',
    'idea.claimParentLabel': '引用父节点',
    'idea.claimParentNone': '无（独立/自动解析）',
    'idea.claimContentPlaceholder': '请输入权利要求正文（如：根据权利要求1所述的……，其特征在于……）',
    'idea.claimSpecPlaceholder': '可选：粘贴说明书或实施例参考文本（默认同时自动检索 chunks_fts 实施例分块）',
    'idea.claimSaveBtn': '保存节点',
    'idea.claimCancelBtn': '取消',
    'idea.claimEditBtn': '编辑',
    'idea.claimDeleteBtn': '删除',
    'idea.claimDeleteConfirm': '确定删除该条权利要求节点？',
    'idea.claimContentRequired': '权利要求编号和正文不能为空',
    'idea.claimSelectIdeaFirst': '请先选择或创建项目',
    'idea.claimPassBadge': '✅ 体检通过（未发现形式与第26条第4款缺陷）',
    'idea.claimFailBadge': '⚠️ 体检发现缺陷',
    'settings.backupDb': '💾 立即备份本地数据库',
    'settings.checkBackup': '🔍 校验热备份完整性',
    'idea.reportJournalDraft': '期刊论文草稿',
    'idea.generateFeatureCards': 'AI 自动提取特征卡',
    'idea.generatingFeatureCards': '正在提取特征卡...',
    'idea.sendToCad': '转 FreeCAD 建模',
    'idea.featureCardsGenerated': '已生成特征卡',
    'idea.featureCardsGenFailed': '提取失败',
    'idea.featureDiffCardA': '卡片 A',
    'idea.featureDiffCardB': '卡片 B',
    'idea.compareFeatureCards': '语义差异比对',
    'idea.comparingFeatureCards': '正在比对...',
    'idea.featureDiffSelectTwo': '请选择两张不同的特征卡片进行比对',
    'idea.featureDiffType': '差异类型',
    'idea.featureDiffNovelty': '新颖性显著性',
    'idea.featureDiffSignificant': '显著',
    'idea.featureDiffNotSignificant': '不显著',
    'idea.featureDiffEquivalence': '语义等价',
    'idea.featureDiffEquivalent': '语义等价',
    'idea.featureDiffNotEquivalent': '存在实质差异',
    'idea.featureDiffFallbackUsed': '（确定性回退）',
    'idea.featureDiffFailed': '比对失败',
    'common.failed': '失败',
    'oar.pdfPreviewFailed': 'PDF 预览失败',
    // ── 2026-11-15 issue #67 词条补全：模板引用但中英均缺失的 99 组（原英文界面回退显示中文/裸键） ──
    'idea.exportConversation': '导出对话',
    'oa.deadline.reminder': 'OA 答复到期提醒',
    'oa.deadline.expired': '已逾期 {days} 天',
    'oa.deadline.urgent': '剩余 {days} 天',
    'oa.adversarial.title': '多轮对抗推演',
    'oa.adversarial.start': '多轮对抗推演',
    'oa.adversarial.progress': '推演中...',
    'oa.adversarial.rounds': '轮次',
    'oa.adversarial.examiner': '审查员质疑',
    'oa.adversarial.agent': '代理师回应',
    'oa.adversarial.confidence': '信心度',
    'oa.adversarial.converged': '已收敛',
    'oa.adversarial.notConverged': '未完全收敛',
    'oa.adversarial.final': '终稿答复书',
    'oa.adversarial.copy': '复制终稿',
    'oa.adversarial.weakPoints': '残留风险点',
    'oa.claimSim.title': '权利要求修改模拟器',
    'oa.claimSim.original': '原始权利要求',
    'oa.claimSim.modified': '修改后权利要求',
    'oa.claimSim.noModified': '请输入修改后的权利要求',
    'oa.claimSim.loading': '模拟审查中...',
    'oa.claimSim.simulate': '模拟审查',
    'oa.claimSim.support': '说明书支持',
    'oa.claimSim.novelty': '新颖性',
    'oa.claimSim.inventiveness': '创造性',
    'oa.claimSim.scope': '保护范围',
    'oa.claimSim.overall': '总体判断',
    'oa.claimSim.risk': '风险等级',
    'oa.claimSim.suggestions': '修改建议',
    'oa.defense.btn': '对方视角防御',
    'oa.defense.loading': '防御分析中...',
    'oa.diff.title': '一审-二审对比分析',
    'oa.diff.from': '第 {n} 轮分析',
    'oa.diff.to': '第 {n} 轮分析',
    'oa.diff.typeChange': '通知书类型变化',
    'oa.diff.newReasons': '新增驳回理由',
    'oa.diff.overcome': '已克服问题',
    'oa.evidence.title': '证据中心',
    'oa.evidence.btn': '自动收集证据',
    'oa.visionFigure.btn': '附图标号与结构核对',
    'oa.visionFigure.loading': '附图视觉核对中...',
    'oa.visionFigure.title': '附图标号与图文拓扑核对结果',
    'oa.visionFigure.error': '附图标号核对失败: ',
    'oa.matrix.btn': '三维特征比对矩阵',
    'oa.matrix.title': '多对比文件三维特征比对矩阵',
    'oa.exportWordKit.btn': '导出 Word 答复套件 (.docx)',
    'oa.evidence.loading': '证据收集中...',
    'oa.evidence.noData': '请先填写专利文本和OA文本',
    'oa.evidence.total': '共 {n} 条证据',
    'oa.evidence.avgRelevance': '平均相关性',
    'oa.evidence.relevance': '相关性',
    'oa.evidence.useInResponse': '用于答复',
    'oa.evidence.inserted': '已插入答复上下文',
    'oa.evidence.empty': '暂无证据',
    'oa.mechanism.title': '技术机制深度分析',
    'oa.panel.btn': '多角色会诊',
    'oa.panel.loading': '4角色会诊中...',
    'oa.panel.fail': '会诊失败',
    'oa.preview.btn': '模拟审查员预判',
    'oa.preview.loading': '审查员预判中...',
    'oa.preview.needResponse': '请先生成答复文本',
    'oa.quality.btn': '质量评估',
    'oa.quality.title': '答复质量评估',
    'oa.quality.loading': '评分中...',
    'oa.quality.total': '总分',
    'oa.quality.grade': '等级',
    'oa.quality.weaknesses': '薄弱点',
    'oa.quality.suggestions': '改进建议',
    'oa.quality.noResponse': '请先生成答复文本',
    'oa.quality.parseFailed': '评分解析失败，无法提取数值评分',
    'oa.quality.scoreError': '评分失败',
    'oa.refs.autoFetch': '自动获取对比文献',
    'oa.refs.fetching': '正在获取对比文献全文...',
    'oa.refs.fetchSuccess': '成功获取 {count} 篇',
    'oa.refs.fetchFail': '获取失败，请手动上传',
    'oa.refs.notFound': '未找到',
    'oa.strategy.btn': '智能推荐策略',
    'oa.strategy.loading': '策略推荐中...',
    'oa.strategy.noStrategy': '未找到策略',
    'oa.strategy.notRecommended': '不推荐',
    'oa.strategy.priority': '优先级',
    'oa.strategy.probability': '成功概率',
    'oa.strategy.reason': '推荐理由',
    'oa.strategy.select': '采用此策略',
    'oa.strategy.selected': '已选择',
    'oar.discussAdd': '继续讨论',
    'oar.importHint': '可继续讨论完善论点，确认无误后点击下方按钮生成答复书',
    'oar.importSuccess': '讨论已恢复',
    'oa.workflow.timeline': 'OA 答复时间线',
    'oa.workflow.newRound': '新建答复轮次',
    'oa.workflow.empty': '暂无 OA 答复记录',
    'oa.workflow.loading': '加载中...',
    'oa.workflow.round': '第 {n} 轮',
    'oa.workflow.totalRounds': '共 {n} 轮',
    'oa.workflow.completed': '已完成 {n} 轮',
    'oa.workflow.oaDate': 'OA 发文日期',
    'oa.workflow.responseDate': '答复日期',
    'oa.workflow.strategy': '采用策略',
    'oa.workflow.qualityScore': '质量评分',
    'oa.workflow.viewDetail': '查看详情',
    'oa.workflow.notes': '备注',
    'oa.workflow.result': '处理结果',
    'oa.workflow.pending': '待处理',
    'oa.workflow.accepted': '已接受',
    'oa.workflow.rejected': '已驳回',
    'oa.workflow.partial': '部分接受',
    'oa.drift.btn': '多轮视图漂移',
    'oa.drift.title': '多轮审查意见演化时间线与一致性红线',
    'oa.drift.needCase': '请先输入或载入专利号/案件号',
    'oa.drift.empty': '当前案件暂无多轮 OA 轮次记录，可先点击「新建答复轮次」记录一审/二审/复审节点',
    'oa.drift.acceptedTitle': '审查员隐含/明确认可的特征（不得误改或削弱）',
    'oa.drift.newPriorArtTitle': '新增对比文件（D3/D4）与新增驳回理由',
    'oa.drift.redlinesTitle': '禁止反言与历史一致性红线（严禁与前轮矛盾）',
    'oa.drift.transitionsTitle': '相邻轮次演化对比',
    'oa.drift.noAccepted': '暂未检出明确或隐含认可的特征',
    'oa.drift.noNewPriorArt': '暂未检出新增对比文件或新增驳回理由',
    'oa.drift.noRedlines': '暂未检出前轮答复中的禁止反言约束',
    // Home page
    'home.title': '创研台',
    'home.subtitle': '从想法到落地 · 决策依据 · 执行方案 · 知识产权保护',
    'home.step1': '描述想法',
    'home.step2': 'AI 分析推演',
    'home.step3': '全网技术调研',
    'home.step4': '可行性报告',
    'home.inputLabel': '描述你的技术想法或创新方案',
    'home.inputPlaceholder': '例如：一种基于液态金属的手机散热方案，利用镓铟合金的高导热性，在手机内部形成微循环散热通道...\n\n支持粘贴文字，也可以拖入文件。越详细，AI 验证越准确。',
    'home.uploadHint': '拖拽文件到此处，或点击上传（PDF / Office / OFD / STEP·STL 三维 / LaTeX / 图片）',
    'home.sidebarMode': '推演模式',
    'home.modeChat': 'AI 对话梳理',
    'home.modeChatShort': '对话梳理',
    'home.modeChatDesc': '先与 AI 讨论，梳理技术方案后再验证',
    'home.modeChatHint': '先与 AI 对话，梳理技术方案、拆解创新点，确认后再推演',
    'home.modeChatBtn': '开始对话',
    'home.modeQuick': '快速推演',
    'home.modeQuickDesc': '6 步快速验证可行性，约 30 秒',
    'home.modeQuickHint': '跳过对话，直接运行 6 步快速推演（约 30 秒）',
    'home.modeDeep': '深度推演',
    'home.modeDeepDesc': '13 步全链路调研，约 2-5 分钟',
    'home.modeDeepHint': '跳过对话，直接运行 13 步深度推演（约 2-5 分钟）',
    'home.historyBtn': '历史项目',
    'home.emptyHint': '⚠️ 请先输入您的技术想法、研究课题，或拖入参考文件后再启动。',
    'home.expertSearcherTitle': '🔍 检索员',
    'home.expertSearcherDesc': '专利+学术全库查全查准、IPC 锚定降噪与 CRAAP 互证',
    'home.expertAnalystTitle': '🔬 技术分析师',
    'home.expertAnalystDesc': '四元组拆解、6 维物理机理深度推演与仿真交付包',
    'home.expertAttorneyTitle': '⚖️ 专利代理师',
    'home.expertAttorneyDesc': '高质量防写窄撰写辅导、FTO 规避与 OA 审查答复',
    'home.expertAcademicTitle': '🎓 学术论文助手',
    'home.expertAcademicDesc': '真实 DOI 文献综述、实验设计与防破新颖性安全锁',
    'home.recentTitle': '最近项目',
    'home.recentViewAll': '全部项目 →',
    'home.quickFetchSummary': '快速导入技术文献（输入专利号或文献编号）',
    'home.quickFetchPlaceholder': '输入专利号 (如 EP1234567, US10000000)',
    'home.quickFetchBtn': '抓取',
    'home.featIdeaTitle': '🧠 AI 推演验证',
    'home.featIdeaDesc': '描述技术想法，AI 全链路分析：新颖性评分、证据链、特征卡片与可行性报告。',
    'home.featSearchTitle': '🔍 专利检索调研',
    'home.featSearchDesc': '在线搜索或本地库检索现有技术，按相关度排序，附统计分析与批量导出。',
    'home.featCompareTitle': '⚖️ 对比与侵权评估',
    'home.featCompareDesc': '本申请与对比文件逐项比对，三步法创造性分析，一键生成一审答复。',
    'home.featOarTitle': '📝 OA 答复与复审',
    'home.featOarDesc': '粘贴审查意见通知书，AI 全链路分析、多轮讨论推演，生成意见陈述书与证据表。',
    'home.workbenchTitle': '功能工作台直达',
    'home.workbenchSub': '每张卡片独立即用 · 本地知识金库自动互通',
    'home.clearDraft': '清空',
    'home.statusSearchOn': '✅ 在线搜索已配置',
    'home.statusSearchOff': 'ℹ️ 在线搜索未配置（可用本地库）',
    'home.statusAiOkNamed': '✅ AI 已配置（{name}）',
    'home.statusAiOk': '✅ AI 服务已配置',
    'home.statusAiErr': '⚠️ {names}（未检测到服务）— 点击设置',
    'home.statusAiOff': '⚠️ AI 未配置 — 点击设置',
    'pageTitle.home': '创研台 InnoForge',
    'pageTitle.search': '技术调研 - 创研台',
    'pageTitle.idea': '创新推演 - 创研台',
    'pageTitle.compare': '方案对比 - 创研台',
    'pageTitle.oar': 'OA 答复分析 - 创研台',
    'pageTitle.ai': 'AI 助手 - 创研台',
    'pageTitle.settings': '设置 - 创研台',
    // Compare page full parity
    'compare.myPatentLabel': '我的专利（本申请）',
    'compare.myPatentPlaceholder': '输入专利号或内部 ID（如 CN900000001A）',
    'compare.uploadBtn': '📎 上传',
    'compare.pasteBtn': '📋 粘贴文本',
    'compare.refLabel': '对比文件',
    'compare.refPlaceholder': '对比文件 {n} — 专利号或 ID',
    'compare.addRef': '+ 添加对比文件',
    'compare.autoFetchRef': '🔍 自动获取引证/相似对比文件',
    'compare.oaLabel': '审查意见通知书（可选 — 一审答复专用）',
    'compare.oaPlaceholder': '请上传 PDF 或粘贴审查意见全文',
    'compare.btnGeneral': '通用对比',
    'compare.btnInventive': '创造性分析（三步法）',
    'compare.btnOa': '一审答复分析',
    'compare.clearBtn': '🗑️ 清空对比',
    'compare.discussHeader': '💬 AI 讨论 — 基于当前对比上下文',
    'compare.discussPlaceholder': '输入你的问题...',
    'compare.discussSend': '发送',
    'compare.pasteModalTitle': '粘贴专利文本',
    'compare.pasteTitlePlaceholder': '文档标题（如：CN900000001A 说明书）',
    'compare.pasteContentPlaceholder': '在此粘贴专利全文内容（权利要求书、说明书等）...',
    'compare.cancel': '取消',
    'compare.confirm': '确定',
    'compare.historyTitle': '🕒 本页最近对比记录',
    'compare.historyClear': '清空记录',
    'compare.historyEmpty': '暂无对比记录。完成一次对比或创造性分析后，将自动保存在本页底部，方便随时一键恢复。',
    'compare.historyRestore': '恢复查看',
    'compare.historyModeGeneral': '通用对比',
    'compare.historyModeInventive': '创造性分析',
    'compare.historyModeOa': '一审答复',
    // OA Response extra controls
    'oar.clearCaseBtn': '🗑️ 清空本案输入',
    'oar.historyEmpty': '暂无历史分析记录。完成一次审查意见分析后，将自动归档显示在本页底部，点击即可一键回看。',
    'oar.historyCount': '共 {n} 件',
    'oar.currentClaimsLabel': '现行权利要求书（可选）',
    'oar.currentClaimsPlaceholder': '可选。粘贴审查意见所针对的那版权项全文（如「1.一种……；2.根据权利要求1……」）。填了才能校验修改有没有删掉限定特征；不填会在产物里标注「扩范围方向未核验」。',
    'oar.numeralCheckBtn': '🔢 标号一致性核查',
    'oar.moreToolsSummary': '🧰 更多专家推演与核查工具（多角色会诊 / 模拟审查员 / 权要修改模拟器 / 导入讨论等）',
    // AI Workbench extra controls
    'ai.clearChatBtn': '🗑️ 清空对话',
    'ai.starterDrafting': '✍️ 专利防写窄体检',
    'ai.starterPhysics': '🔬 物理机理与3-5年演进',
    'ai.starterClaims': '⚖️ 权要边界与规避设计',
    'ai.starterAcademic': '🎓 学术综述与论文辅导',
    'ai.sidebarSearchLabel': '搜索选项',
    'ai.sidebarRoleLabel': '角色预设',
    'ai.sidebarRoleHint': '选择角色以定制 AI 回复风格和专业知识',
    'ai.roleGeneral': '通用助手',
    'ai.roleDrafting': '✍️ 专利高质量撰写辅导（防写窄/3-5年）',
    'ai.roleAcademic': '🎓 学术论文与综述助手（真实DOI/防破新颖性）',
    'ai.roleExaminer': '专利审查专家',
    'ai.roleOa': 'OA 答复专家',
    'ai.roleClaims': '权利要求分析师',
    'ai.roleBrainstorm': '发明人头脑风暴',
    // Settings page full parity
    'settings.pageHeading': '系统设置',
    'settings.backBtn': '← 返回原工作页',
    'settings.serpapiTitle': '🔑 SerpAPI 搜索配置（多 Key 轮询）',
    'settings.serpapiDesc': '配置多个 SerpAPI Key 自动轮询，突破单账号每月 250 次限制。未配置时自动回退本地数据库。',
    'settings.serpapiReg': '注册地址：',
    'settings.serpapiAddKey': '+ 添加 SerpAPI Key',
    'settings.saveBtn': '保存',
    'settings.serpapiBalanceTitle': '📊 SerpAPI 余额 / 用量',
    'settings.serpapiBalanceHint': '点击查询加载...',
    'settings.serpapiBalanceRefresh': '🔄 刷新余额',
    'settings.agentTitle': '🤖 AI 搜索编排（队列 #2）',
    'settings.aiConfigSuffix': '配置',
    'settings.aiConfigDesc': '当前默认 AI 服务商，用于专利分析、创意验证等。',
    'settings.aiProviderLabel': 'AI 服务商',
    'settings.aiApiKeyLabel': 'API 密钥',
    'settings.aiApiKeyPlaceholder': '输入 API Key',
    'settings.aiKeyLink': '→ 获取 API Key',
    'settings.aiBaseUrlLabel': '接口地址（Base URL）',
    'settings.aiModelDefaultLabel': 'AI 模型（默认）',
    'settings.aiModelsQueryBtn': '🔍 查询可用模型',
    'settings.aiModelCustomLabel': '自定义模型名称',
    'settings.aiModelCustomPlaceholder': '自定义模式请手动输入模型名',
    'settings.aiModelHint': '选择模型或切换至自定义输入',
    'settings.aiModelExpertLabel': '专家模型（深度分析）',
    'settings.aiModelExpertCustomLabel': '自定义专家模型名称',
    'settings.aiModelExpertHint': '用于创新推演、创造性分析、侵权评估等高推理任务',
    'settings.googleAuthTitle': '🔐 Google 高级认证（Gemini 更高额度）',
    'settings.googleAuthDesc': 'Google 账号认证后可获得比免费 API Key 更好的频率限制和配额。',
    'settings.gcloudTitle': '方式一：gcloud CLI 自动识别',
    'settings.gcloudDetectBtn': '🔄 检测 gcloud 状态',
    'settings.gcloudLoginBtn': '🔑 通过 gcloud CLI 登录',
    'settings.oauthSummary': '⚙️ 备用方式：浏览器 OAuth（需配置 OAuth 同意屏幕）',
    'settings.oauthSaveBtn': '保存凭据',
    'settings.geminiCliTitle': '方式三：Gemini CLI 子进程模式',
    'settings.geminiCliDetectBtn': '🔄 检测 Gemini CLI',
    'settings.geminiCliEnable': '启用 Gemini CLI 模式',
    'settings.statusTitle': 'ℹ️ 当前配置状态',
    'settings.budgetTitle': '🛡️ AI 调用次数与 Token 硬熔断设置',
    'settings.budgetDesc': '防止流水线或循环对话失控消耗配额。设为 0 表示不限制；达到上限时后端将硬阻断新的 AI 请求。',
    'settings.budgetDailyCalls': '单日调用次数上限 (次/天)',
    'settings.budgetDailyTokens': '单日总 Token 上限 (Tokens/天)',
    'settings.budgetIdeaTokens': '单创意 Token 上限 (Tokens/创意)',
    'settings.budgetSaveBtn': '保存熔断阈值',
    'settings.routerTitle': '🧭 四角色 AI 模型路由表（Model Router）',
    'settings.routerDesc': '后端统一按任务角色自动分发至快模型、强推理、视觉多模态与严格 JSON 校验四类通道。',
    // Idea workbench full EN/ZH parity
    'idea.historyToggle': '📂 历史创意',
    'idea.homeLink': '首页',
    'idea.newBtn': '+ 新建',
    'idea.modeLabel': '推演模式:',
    'idea.modeQuick': '快速推演',
    'idea.modeDeep': '深度推演',
    'idea.modeDeepHint': '13 步流水线 + 多角度 AI 分析',
    'idea.decomposeBtn': '🧩 四元组结构化拆解',
    'idea.quadTitle': '🧩 研发问题四元组（查新前可微调聚焦真重点）',
    'idea.quadObjLabel': '1. 核心技术对象',
    'idea.quadTargetLabel': '2. 量化目标效果',
    'idea.quadConstraintsLabel': '3. 工程边界约束（分号分隔）',
    'idea.quadContradictionLabel': '4. 核心物理矛盾对',
    'idea.quadApplyBtn': '✅ 回填为结构化描述',
    'idea.quadCloseBtn': '收起',
    'idea.tabOverview': '📊 概览',
    'idea.tabEvidence': '🔍 证据链',
    'idea.tabFeatures': '🧩 特征卡片',
    'idea.tabClaims': '🌳 权利要求树',
    'idea.tabFindings': '🔑 关键发现',
    'idea.tabMemory': '🧠 记忆',
    'idea.tabChat': '💬 讨论',
    'idea.tabReport': '📄 报告',
    'idea.tabVersions': '📜 版本历史',
    'idea.headingEvidence': '🔗 证据链',
    'idea.headingFeatures': '🧩 特征卡片',
    'idea.headingFindings': '🔑 关键发现',
    'idea.headingReport': '📄 报告',
    'idea.reportFull': '完整版',
    'idea.reportTechnical': '技术版',
    'idea.reportPatent': '⚖️ 专利代理师版',
    'idea.reportExecutive': '精简版',
    'idea.reportPlaceholder': '完成推演后可查看报告',
    'idea.reportOpenNewTab': '在新窗口打开',
    'idea.searchResultsTitle': '🔎 检索结果',
    'idea.webResultsCount': '网络结果 ({count})',
    'idea.patentResultsCount': '专利结果 ({count})',
    'idea.stageBreakdown': '一阶段词面/在线 {stage1} 件 · 二阶段引文/同IPC雪球补漏 {snowball} 件',
    'idea.sourceSnowball': '二阶段雪球补漏',
    'idea.sourceLocalDb': '本地知识库',
    'idea.sourceOnline': '在线专利源',
    'idea.snowballSectionTitle': '🕸️ 二阶段引文 / 同族 / 同 IPC 语义雪球补漏 ({count})',
    'idea.stage1SectionTitle': '📋 一阶段词面与在线专利命中 ({count})',
    'idea.openPatentLink': '查看专利原文 ↗',
    'idea.lastErrorReason': '中断原因：',
    'auth.lockedTitle': '🔒 当前服务已开启访问令牌保护，数据接口被拒绝访问（你的历史记录仍完好保存在本机数据库中）。',
    'auth.tokenPlaceholder': '粘贴访问令牌',
    'auth.unlockBtn': '解锁并保持 30 天',
    'auth.dismiss': '关闭',
    // Patent Detail extra EN/ZH parity
    'detail.loadFullBtn': '📄 加载全文',
    'detail.viewOriginalPdfBtn': '📑 查看原版 PDF',
    'detail.printPdfBtn': '🖨️ 打印 / 保存 PDF',
    'detail.compareBtn': '⚖️ 对比分析',
    'detail.collectBtn': '⭐ 收藏',
    'detail.addTagPlaceholder': '添加标签...',
    'detail.tabDrawings': '📐 图纸',
    'detail.analyzeClaimsBtn': '🔍 分析权利要求',
    'detail.drawingsPlaceholder': '加载全文后可查看图纸',
    'detail.uploadPickBtn': '📎 选择对比文件（可多选）',
    'detail.uploadClearBtn': '清空已选',
    'detail.legalActive': '有效授权 (Active)',
    'detail.legalPending': '实审中 (Pending)',
    'detail.legalExpired': '期满失效 (Expired)',
    'detail.legalRejected': '驳回/撤回 (Rejected)',
    'detail.legalUnknown': '未知 (Unknown)',
    'detail.cnipaMissingHint': '该专利较新，Google Patents 暂未收录全文/图纸。请在国知局打开该专利详情页用伴侣插件补收，或直接上传官方 PDF/OFD 补全：',
    'detail.openCnipaFullBtn': '🏛️ 去国知局查全文（已复制公开号）',
    'detail.uploadFullBtn': '📤 上传全文 PDF/OFD 补全',
    'detail.uploadingFull': '⏳ 正在解析并合并全文...',
    'detail.uploadFullDone': '✅ 全文已补全入库，正在刷新页面...',
    'detail.uploadFullFail': '上传补全未命中匹配记录',
    // CNIPA Companion Search & Clipper
    'cnipa.toolbarBtn': '🏛️ 国知局直达/收录',
    'cnipa.panelTitle': '🏛️ 国知局人工检索直达 & 伴侣插件一键收录',
    'cnipa.closeBtn': '收起',
    'cnipa.partATitle': '方案 A：检索式直达 + 导出表批量导入',
    'cnipa.partADesc': '由你用自己的国知局账号正常登录检索，创研台自动把上方条件转成标准表达式；查到的大量结果可导出表格到底部批量导入。',
    'cnipa.pssLabel': '国知局命令检索式 (pss-system)：',
    'cnipa.cnLabel': '中文高级检索参考式：',
    'cnipa.syncBtn': '🔄 同步上方条件',
    'cnipa.copyPssBtn': '📋 复制命令式',
    'cnipa.copyCnBtn': '📋 复制中文式',
    'cnipa.openAdvancedBtn': '🔗 打开国知局高级检索',
    'cnipa.openCommandBtn': '🔗 打开国知局命令检索',
    'cnipa.openEpubBtn': '🔗 打开专利公布公告网',
    'cnipa.jumpBulkBtn': '📥 导入国知局导出表',
    'cnipa.partBTitle': '方案 B：Chrome/Edge 伴侣插件一键收录',
    'cnipa.partBDesc': '装一次后，你在浏览器登录国知局查看详情或结果列表时，点右下角「📥 收录到创研台」直接同步著录、摘要、主权项与法律状态。',
    'cnipa.downloadZipBtn': '📦 下载伴侣插件 (.zip)',
    'cnipa.copyOriginBtn': '📋 复制本机服务地址',
    'cnipa.installSteps': '1) 解压 ZIP；2) 打开 chrome://extensions 或 edge://extensions 开启开发者模式→加载已解压的扩展程序；3) 扩展弹窗内测试连接本机地址即可使用。',
    'cnipa.copiedExpr': '✅ 已复制检索式，粘贴到国知局检索框即可查询。',
    'cnipa.openedAndCopied': '✅ 已复制当前检索式并打开国知局页面，请在你登录后的页面粘贴检索。',
    'cnipa.openedOnly': '🔗 已打开国知局官方页面（当前条件为空，可直接登录检索）。',
    'cnipa.copiedOrigin': '✅ 已复制本机服务地址：',
    'cnipa.copyFailed': '⚠️ 浏览器禁止自动复制，请手动全选复制。',
    'cnipa.queryBuilding': '⏳ 正在生成国知局检索式...',
    'cnipa.queryReady': '✅ 检索式已同步上方筛选条件。'
  },
  en: {
    'cad.draw': 'FreeCAD Drawing',
    'cad.drawing': 'FreeCAD Drawing',
    'cad.checking': 'Checking FreeCAD…',
    'cad.notDetected': 'FreeCAD not detected. Click "Detect & Start" to try.',
    'cad.checkTimeout': 'Detection timed out. Click "Detect & Start" to retry.',
    'cad.starting': 'Starting FreeCAD…',
    'cad.briefing': 'Preparing the complete drawing brief…',
    'cad.revision': 'Revision',
    'cad.preview': 'FreeCAD model preview',
    'cad.assumptions': 'Current assumptions',
    'cad.valid': 'Shape validation passed',
    'cad.invalid': 'Shape needs review',
    'cad.continue': 'Continue modifying',
    'cad.fullscreen': 'Fullscreen',
    'cad.close': 'Close',
    'cad.unavailable': 'FreeCAD unavailable',
    'cad.textContinues': 'Text chat is still available.',
    'cad.retry': 'Retry',
    'cad.failed': 'Drawing failed',
    'cad.continuePrompt': 'Continue modifying the previous model: ',
    'cad.settingsTitle': 'FreeCAD Visual Drawing',
    'cad.settingsHint': 'Use the local AionCAD bridge to start FreeCAD and return model previews directly to chat. No Docker or separate sandbox is required.',
    'cad.detectStart': 'Detect and start',
    'agent.desc': 'When the search finds nothing, AI rewrites and retries; when it finds results, AI reranks them with a recommendation reason. Turning this off restores legacy search behavior exactly. Orchestration LLM calls share a daily budget.',
    'agent.rerankLabel': 'Enable AI rerank (results ordered by AI relevance score with a recommendation reason)',
    'agent.budgetLabel': 'LLM orchestration daily budget (rewrite+rerank combined, 1-10000)',
    'agent.save': 'Save',
    'agent.saved': 'AI search orchestration settings saved',
    'agent.saveFailed': 'Save failed',
    'agent.budgetInvalid': 'Daily budget must be an integer between 1 and 10000',
    'cad.workspaceLabel': 'AionCAD workspace',
    'cad.workspacePlaceholder': 'For example, D:\\tools\\aioncad',
    'cad.workspaceHint': 'Choose the AionCAD directory containing bootstrap_bridge.ps1. Leave it blank to connect only to an already-running compatible bridge.',
    'cad.autoStart': 'Start FreeCAD automatically when drawing',
    'cad.autoStartHint': 'When disabled, drawing will not launch local programs. Use “Detect and start” here when needed.',
    'cad.saveSettings': 'Save FreeCAD settings',
    'cad.saving': 'Saving FreeCAD settings…',
    'cad.saved': 'FreeCAD settings saved',
    'cad.status.ready': 'FreeCAD is ready',
    'cad.status.starting': 'FreeCAD is starting',
    'cad.status.unavailable': 'FreeCAD is unavailable',
    'cad.status.unsupported': 'Automatic FreeCAD startup is unsupported on this platform',
    'cad.settingsError.workspace_too_long': 'The AionCAD workspace path is too long',
    'cad.settingsError.workspace_not_absolute': 'Enter an absolute AionCAD workspace path',
    'cad.settingsError.workspace_not_found': 'The AionCAD workspace could not be found',
    'cad.settingsError.workspace_invalid': 'This directory does not contain bootstrap_bridge.ps1',
    'cad.settingsError.save_failed': 'Could not save FreeCAD settings. Please try again.',
    'cad.error.invalid_request': 'The drawing request or context is invalid',
    'cad.error.parent_read_failed': 'Could not read the model revision to continue',
    'cad.error.parent_not_found': 'The model revision to continue does not exist',
    'cad.error.parent_context_mismatch': 'That model revision does not belong to this conversation',
    'cad.error.freecad_unavailable': 'FreeCAD could not be started. Text chat remains available.',
    'cad.error.draw_failed': 'FreeCAD could not complete this drawing. Text chat remains available.',
    'cad.error.save_failed': 'Could not save the FreeCAD revision',
    'cad.error.history_failed': 'Could not load FreeCAD history',
    'cad.error.step_unavailable': 'This revision has no STEP file',
    'cad.error.invalid_format': 'That download format is unsupported',
    'cad.error.artifact_read_failed': 'Could not read the FreeCAD revision',
    'cad.error.artifact_not_found': 'The FreeCAD revision does not exist',
    'cad.error.invalid_path': 'The FreeCAD artifact path is invalid',
    'cad.error.root_unavailable': 'The FreeCAD artifact directory is unavailable',
    'cad.error.file_not_found': 'The FreeCAD artifact file does not exist',
    'cad.error.response_failed': 'Could not return the FreeCAD artifact file',
    'nav.home': 'Home',
    'nav.search': 'Research',
    'nav.idea': 'Deep Reasoning',
    'nav.compare': 'Compare',
    'nav.oar': 'OA Reply',
    'nav.ai': 'AI Assistant',
    'nav.settings': 'Settings',
    'sidebar.brandSub': 'R&D Workbench',
    'sidebar.nav': 'Navigation',
    'sidebar.specialists': 'Specialists',
    'sidebar.lang': 'Language',
    'nav.patentCoach': 'Patent Attorney',
    'nav.academicCoach': 'Academic Paper',
    'nav.tip.home': 'Describe a technical idea to start AI co-design, quick verify, or deep research',
    'nav.tip.idea': '4-tuple decomposition, 6D physics reasoning, BOM & LaTeX deliverables',
    'nav.tip.search': 'Global patent + academic omni-search, IPC anchoring & CRAAP scoring',
    'nav.tip.compare': 'Multi-document technical comparison, 3-step inventiveness & FTO check',
    'nav.tip.oar': 'Official OA response, pre-filing devil examiner & peer-review rebuttal',
    'nav.tip.ai': 'General multimodal R&D assistant with file & diagram analysis',
    'nav.tip.settings': 'Configure AI providers, search keys, model router & DB backup',
    'nav.tip.patentCoach': 'Anti-narrowing claim drafting coach, FTO design-around & claim strategy',
    'nav.tip.academicCoach': 'Verified-DOI literature review, experiment design & novelty-lock guard',
    'ai.title': 'AI Assistant',
    'ai.hint': 'Ask me about technical topics: feasibility analysis, solution comparison, patent review, technology roadmaps, etc.',
    'ai.placeholder': 'Enter your question...',
    'ai.send': 'Send',
    'ai.thinking': 'Thinking...',
    'ai.fail': 'Request failed',
    'ai.webSearch': 'Web Search',
    'ai.searching': 'Searching the web...',
    'ai.retry': '🔄 Retry',
    'ai.stop': '■ Stop',
    'ai.viewImage': '[Image]',
    'ai.quote': 'Quote',
    'ai.exportConclusions': '📝 Export Conclusions',
    'ai.exporting': 'Exporting...',
    'ai.loadMore': 'Load more messages',
    'compare.title': 'Solution Comparison',
    'compare.patent1': 'Patent 1 (ID or patent number)',
    'compare.patent2': 'Patent 2 (ID or patent number)',
    'compare.placeholder1': 'Enter patent ID or number',
    'compare.placeholder2': 'Enter patent ID or number',
    'compare.btn': 'Start Comparison',
    'compare.analyzing': 'AI is analyzing, please wait...',
    'compare.result': 'Comparison Results',
    'compare.fail': 'Analysis failed',
    'compare.alert': 'Please enter two patent IDs or numbers',
    'compare.stop': '■ Stop',
    'compare.exportConclusions': '📝 Export Conclusions',
    'compare.exporting': 'Exporting...',
    'idea.title': 'Innovation Reasoning',
    'idea.hint': 'Enter your technical idea. AI will analyze it from multiple angles, search related patents and literature, and generate a feasibility report.',
    'idea.titleLabel': 'Idea Title',
    'idea.titlePlaceholder': 'Summarize your idea in one sentence...',
    'idea.descLabel': 'Detailed Description',
    'idea.descPlaceholder': 'Describe your idea, technical approach, use cases...',
    'idea.submit': 'Submit & Analyze',
    'idea.clear': 'Clear',
    'idea.analyzing': 'Analyzing...',
    'idea.done': 'Analysis Complete',
    'idea.timeout': 'Analysis timed out (>3 min). Check AI service or switch provider in Settings.',
    'idea.step1': '1. Searching web for related technologies',
    'idea.step2': '2. Searching global technical literature',
    'idea.step3': '3. Searching local knowledge base',
    'idea.step4': '4. AI deep analysis (60-90 seconds)',
    'idea.submitting': 'Submitting...',
    'idea.webResults': 'Web Research Results',
    'idea.patentResults': 'Related Technical Literature',
    'idea.history': 'History',
    'idea.historyEmpty': 'History will appear after submitting ideas',
    'idea.scoreHigh': 'Highly Original',
    'idea.scoreMid': 'Moderately Novel',
    'idea.scoreLow': 'Many Similar Solutions Exist',
    'idea.alertTitle': 'Please enter an idea title',
    'idea.alertDesc': 'Please enter a description',
    'idea.serverError': 'Server error',
    'idea.submitFail': 'Submission failed',
    'idea.analyzeFail': 'Analysis failed',
    'idea.analyzeError': 'Analysis service error',
    'idea.discussTitle': '💬 Continue Discussion',
    'idea.generateSummary': '📋 Generate Summary',
    'idea.chatPlaceholder': 'Continue discussing this solution...',
    'idea.send': 'Send',
    'idea.stop': '■ Stop',
    'idea.chatDepth': 'Discussion Depth:',
    'idea.depthShallow': 'Shallow (Explore)',
    'idea.depthMedium': 'Medium (Converge)',
    'idea.depthDeep': 'Deep (Socratic)',
    'idea.exportConclusions': '📝 Export Conclusions','idea.exportConversation': '📥 Export Conversation',
    'idea.unsupportedChatFile': 'Chat attachments only support plain text files (.txt/.md/.csv/.json/.xml/.yaml etc.) and images. PDF/DOCX not supported.',
    'idea.fileReadFailed': 'Failed to read file: {name}. Please re-add it.',
    'idea.imageTooLarge': 'Image file {name} exceeds 10MB limit',
    'idea.textFileTooLarge': 'Text file {name} exceeds 200KB limit. Please shorten and try again.',
    'detail.analyze': 'AI Analysis',
    'detail.analyzing': 'AI is analyzing...',
    'detail.result': 'AI Analysis Result',
    'detail.fail': 'Analysis failed',
    'detail.tabAbstract': 'Abstract',
    'detail.tabClaims': 'Claims',
    'detail.tabDesc': 'Description',
    'detail.tabAiChat': 'AI Chat',
    'detail.tabCitations': 'Citations & Family',
    'detail.refreshCitations': 'Refresh Citation Graph',
    'detail.legalStatusSave': 'Save Status',
    'detail.chatPlaceholder': 'Ask me anything about this patent...',
    'detail.send': 'Send',
    'detail.stop': '■ Stop',
    'detail.exportConclusions': '📝 Export Conclusions',
    'detail.exporting': 'Exporting...',
    'detail.upload': 'Compare with Custom Documents (Patents / Papers / Specs)',
    'detail.uploadHint': 'Upload 1–5 custom files (patents, journal papers PDF, DOCX disclosures, TXT/MD, or drawings) for cross-document AI analysis',
    'detail.uploadBtn': 'Start Comparison',
    'detail.similar': 'Similar Patents',
    'detail.similarLoading': 'Loading...',
    'detail.similarNone': 'No similar patents found',
    'detail.similarFail': 'Failed to load',
    'detail.enriching': 'Fetching full patent details from Google Patents...',
    'detail.enrichDone': 'Full patent details loaded (claims, description, etc.)',
    'detail.enrichFail': 'Failed to fetch details',
    'detail.selectFile': 'Please select a file',
    'detail.uploadAnalyzing': 'Analyzing...',
    // Search page
    'search.title': 'Research',
    'search.placeholder': 'Enter keywords, patent number, inventor or applicant',
    'mode.local': 'Local',
    'mode.online': 'Online',
    'mode.omni': '🌐 AI Omni Search',
    'mode.academic': '🎓 Academic Papers',
    'region.auto': 'Auto',
    'region.cn': 'China',
    'region.intl': 'International',
    'type.auto': 'Smart',
    'type.inventor': 'Inventor',
    'type.applicant': 'Applicant',
    'type.patentNumber': 'Patent No.',
    'type.keyword': 'Keyword',
    'country.all': 'All Countries',
    'sort.relevance': 'Relevance',
    'sort.new': 'Newest First',
    'sort.old': 'Oldest First',
    'btn.search': 'Search',
    'btn.stats': 'Statistics',
    'btn.export': 'Export',
    'history.title': 'Search History',
    'history.clear': 'Clear',
    'stats.title': 'Statistics',
    'alert.searchFail': 'Search failed',
    'settings.title': 'System Settings',
    'ai.costTitle': 'AI Usage Stats (Last 30 Days)',
    'ai.totalCalls': 'Total Calls',
    'ai.totalInputTokens': 'Input Tokens',
    'ai.totalOutputTokens': 'Output Tokens',
    'ai.totalCost': 'Estimated Cost',
    // EPO OPS credential slots (MA5a)
    'settings.epoTitle': '🌐 EPO OPS Search Settings (European Patent Office Open Data)',
    'settings.epoHint': 'Once EPO OPS credentials are configured, online search adds the EPO source to the provider chain. Consumer Key and Consumer Secret must be configured as a pair; without them the app falls back to the local database.',
    'settings.epoRegister': 'Register here',
    'settings.epoKeyLabel': 'EPO OPS Consumer Key',
    'settings.epoKeyPlaceholder': 'Enter EPO OPS Consumer Key',
    'settings.epoKeyHint': 'Shown as plain text for verification; the API only returns a masked value after saving.',
    'settings.epoSecretLabel': 'EPO OPS Consumer Secret',
    'settings.epoSecretPlaceholder': 'Enter EPO OPS Consumer Secret',
    'settings.epoSecretHint': 'Shown as a password field; the API only returns a masked value after saving.',
    'settings.epoSave': 'Save EPO OPS Credentials',
    'settings.epoTestBtn': '🔌 Test EPO Connection',
    'settings.epoTesting': '⏳ Requesting EPO OAuth2 token and running a live search check...',
    'settings.epoPairHint': 'Both Consumer Key and Consumer Secret are required to take effect.',
    'settings.epoSaved': 'EPO OPS credentials saved',
    'settings.epoSaveFail': 'Failed to save EPO OPS credentials',
    'settings.bochaTitle': '🇨🇳 Domestic Direct Search (Bocha Web Search BYOK)',
    'settings.bochaHint': 'Optional BYOK source (zero requests when unset). Enables direct Chinese patent & technical web discovery without VPN, integrated into online fallback and AI Omni Search.',
    'settings.bochaRegister': 'Get API Key',
    'settings.bochaKeyLabel': 'Bocha API Key',
    'settings.bochaKeyPlaceholder': 'Enter Bocha Open Platform API Key (sk-...)',
    'settings.bochaKeyHint': 'Stored locally in SQLite and returned masked only.',
    'settings.bochaSave': 'Save Bocha Key',
    'settings.bochaSaved': 'Bocha API Key saved',
    'settings.bochaSaveFail': 'Failed to save Bocha API Key',
    'settings.bochaStatusOn': '✅ Bocha Direct Search configured',
    'settings.bochaStatusOff': 'Bocha Direct Search not configured',
    'settings.epoNetworkFail': 'EPO OPS credential request failed',
    'settings.epoStatusOn': '✅ EPO OPS configured (online search enabled)',
    'settings.epoStatusHalf': '⚠️ EPO OPS is half-configured; both halves must be set to take effect',
    'settings.epoStatusOff': 'ℹ️ EPO OPS not configured',
    // OA Response page
    'oar.title': 'OA Response Analysis',
    'oar.typeLabel': 'Response Type',
    'oar.typeFirstExam': '1st/2nd Office Action',
    'oar.typeAbnormal': 'Abnormal Application',
    'oar.typeRejectReview': 'Re-examination',
    'oar.typeSecondRejection': '2nd Rejection Response',
    'oar.typeReexaminationRequest': 'Reexamination Request',
    'oar.typeReexaminationDecision': 'Reexamination Decision',
    'oar.typeAdminLawsuit': 'Administrative Lawsuit',
    'oar.typePreFilingDevil': '😈 Pre-Filing Devil Examiner',
    'oar.typePeerReviewRebuttal': '🎓 Peer-Review Rebuttal',
    'oar.errorHint': 'Please check AI provider config:',
    'oar.errorHintLink': 'Go to Settings',
    'oar.myPatent': 'My Patent (This Application)',
    'oar.myPatentPlaceholder': 'Enter patent number or internal ID',
    'oar.lookup': 'Search DB',
    'oar.lookupFail': 'Patent not found in local DB',
    'oar.oaLabel': 'Office Action',
    'oar.oaPlaceholder': 'Paste office action text or upload file',
    'oar.refLabel': 'Reference Documents',
    'oar.refPlaceholder': 'Reference {n} — patent number or ID',
    'oar.addRef': 'Add Reference',
    'oar.btnAnalyze': 'Start Analysis',
    'oar.analyzing': 'Analyzing...',
    'oar.analyzingHint': 'AI is analyzing, please wait 1-3 minutes',
    'oar.result': 'Analysis Result',
    'oar.fail': 'Analysis failed',
    'oar.alertPatent': 'Please enter your patent or upload file',
    'oar.alertOA': 'Please upload or paste office action',
    "oa.refs.autoFetch": "Auto-fetch references",
    "oa.refs.fetching": "Fetching reference full text...",
    "oa.refs.fetchSuccess": "Fetched {count} references",
    "oa.refs.fetchFail": "Fetch failed, please upload manually",
    "oa.refs.notFound": "Full text not found",
    "oa.mechanism.title": "Technical Mechanism Comparison",
    "oa.mechanism.domain": "Technical Domain",
    "oa.mechanism.principle": "Working Principle",
    "oa.mechanism.motivation": "Combination Motivation",
    "oa.mechanism.synergy": "Synergistic Effect",
    "oa.panel.btn": "Multi-role Panel",
    "oa.panel.loading": "4-role consultation in progress...",
    "oa.panel.fail": "Panel failed",
    "oa.preview.btn": "Examiner Preview",
    "oa.preview.loading": "Examiner previewing...",
    "oa.preview.needResponse": "Please generate response first",
    "oa.defense.btn": "Defense Analysis",
    "oa.defense.loading": "Defense analyzing...",
    "oa.strategy.btn": "Recommend Strategy",
    "oa.adversarial.title": "Adversarial Deliberation",
    "oa.adversarial.rounds": "Rounds",
    "oa.adversarial.focus": "Focus Issue",
    "oa.adversarial.start": "Adversarial Deliberation",
    "oa.adversarial.progress": "Deliberating...",
    "oa.adversarial.examiner": "Examiner Challenge",
    "oa.adversarial.agent": "Agent Response",
    "oa.adversarial.confidence": "Confidence",
    "oa.adversarial.final": "Final Response",
    "oa.adversarial.weakPoints": "Remaining Weak Points",
    "oa.adversarial.converged": "Converged",
    "oa.adversarial.notConverged": "Not Fully Converged",
    "oa.adversarial.severity.high": "High",
    "oa.adversarial.severity.medium": "Medium",
    "oa.adversarial.severity.low": "Low",
    "oa.adversarial.copy": "Copy Final",
    "oa.adversarial.export": "Export",
    "oa.strategy.loading": "Recommending strategy...",
    "oa.strategy.probability": "Success Probability",
    "oa.strategy.priority": "Priority",
    "oa.strategy.reason": "Reason",
    "oa.strategy.notRecommended": "Not Recommended",
    "oa.strategy.select": "Use This Strategy",
    "oa.strategy.selected": "Selected",
    "oa.strategy.noStrategy": "No strategy found",
    "oa.quality.btn": "Quality Score",
    "oa.quality.loading": "Scoring...",
    "oa.quality.title": "Response Quality Assessment",
    "oa.quality.total": "Total",
    "oa.quality.grade": "Grade",
    "oa.quality.logic": "Logic",
    "oa.quality.evidence": "Evidence",
    "oa.quality.distinction": "Distinction",
    "oa.quality.modification": "Modification",
    "oa.quality.tone": "Tone",
    "oa.quality.completeness": "Completeness",
    "oa.quality.weaknesses": "Weaknesses",
    "oa.quality.suggestions": "Suggestions",
    "oa.quality.detail": "Detail",
    "oa.quality.notApplicable": "N/A",
    "oa.quality.noResponse": "Please generate response first",
    "oa.quality.scoreError": "Scoring failed",
    "oa.quality.parseFailed": "Score parsing failed: unable to extract numeric score",
    "oa.quality.outOfBoundsWarn": "Score is outside expected range",
    "oa.claimSim.title": "Claim Modification Simulator",
    "oa.claimSim.original": "Original Claims",
    "oa.claimSim.modified": "Modified Claims",
    "oa.claimSim.simulate": "Simulate Examination",
    "oa.claimSim.loading": "Simulating...",
    "oa.claimSim.support": "Spec Support",
    "oa.claimSim.novelty": "Novelty",
    "oa.claimSim.inventiveness": "Inventiveness",
    "oa.claimSim.scope": "Scope",
    "oa.claimSim.overall": "Overall",
    "oa.claimSim.suggestions": "Suggestions",
    "oa.claimSim.risk": "Risk Level",
    "oa.claimSim.noModified": "Please enter modified claims",
    "oa.diff.title": "First-Second Examination Diff",
    "oa.diff.newReasons": "New Rejection Reasons",
    "oa.diff.overcome": "Overcome Issues",
    "oa.diff.refChange": "Reference Changes",
    "oa.diff.noHistory": "No History OA Records",
    "oa.diff.loading": "Loading history comparison...",
    "oa.diff.from": "Round {n}",
    "oa.diff.to": "Round {n}",
    "oa.diff.typeChange": "Type Change",
    "oa.diff.claimChange": "Claim Changes",
    "oa.diff.injectHistory": "First exam history context injected",
    "oa.diff.onlyOne": "Only one OA round, cannot compare",
    "oa.deadline.reminder": "OA Response Deadline Reminders",
    "oa.deadline.urgent": "{days} days remaining",
    "oa.deadline.expired": "Overdue {days} days",
    "oa.workflow.timeline": "OA Timeline",
    "oa.workflow.round": "Round",
    "oa.workflow.newRound": "New Round",
    "oa.workflow.result": "Result",
    "oa.workflow.pending": "Pending",
    "oa.workflow.accepted": "Accepted",
    "oa.workflow.rejected": "Rejected",
    "oa.workflow.partial": "Partially Accepted",
    "oa.workflow.strategy": "Strategy",
    "oa.workflow.compare": "Compare Rounds",
    "oa.workflow.noRounds": "No OA rounds recorded",
    "oa.workflow.createRound": "Create New Round",
    "oa.workflow.roundType": "OA Type",
    "oa.workflow.oaDate": "OA Date",
    "oa.workflow.responseDate": "Response Date",
    "oa.workflow.qualityScore": "Quality Score",
    "oa.workflow.notes": "Notes",
    "oa.workflow.saveResult": "Save Result",
    "oa.workflow.loading": "Loading timeline...",
    "oa.workflow.empty": "No OA workflow records for this patent",
    "oa.workflow.totalRounds": "{n} rounds total",
    "oa.workflow.completed": "{n} rounds completed",
    "oa.workflow.viewDetail": "View Detail",
    "oa.evidence.btn": "Collect Evidence",
    "oa.evidence.title": "Evidence Center",
    "oa.evidence.specSupport": "Spec Support",
    "oa.evidence.distinction": "Distinction",
    "oa.evidence.techEffect": "Technical Effect",
    "oa.evidence.priorArt": "Prior Art Deficiency",
    "oa.evidence.experimental": "Experimental Data",
    "oa.evidence.relevance": "Relevance",
    "oa.evidence.useInResponse": "Use in Response",
    "oa.evidence.summary": "Summary",
    "oa.evidence.loading": "Collecting evidence...",
    "oa.evidence.empty": "No evidence yet. Click \"Collect Evidence\" to start.",
    "oa.evidence.total": "{n} evidence items",
    "oa.evidence.avgRelevance": "Avg Relevance",
    "oa.evidence.inserted": "Inserted into response context",
    "oa.evidence.noData": "Please fill in patent text and OA text first",
    'oar.alertEmptyContent': 'Content cannot be empty',
    'oar.copy': '📋 Copy Text',
    'oar.export': '📥 Export Markdown',
    'oar.discussTitle': '💬 AI Discussion — Based on OA Context',
    'oar.discussHint': 'OA context loaded. Ask your questions.',
    'oar.discussBtn': '💬 AI Discussion',
    'oar.discussInput': 'Enter your question...',
    'oar.send': 'Send',
    'oar.stop': '■ Stop',
    'oar.exportConclusions': '📝 AI Summary',
    'oar.exportTranscript': '📥 Export Full Discussion Record',
    'oar.exporting': 'Exporting...',
    'oar.exportFail': 'Not enough discussion content',
    'oar.discussHistoryTitle': 'Discussion History',
    'oar.discussHistoryDesc': 'Select a past discussion to continue, or start a new one',
    'oar.discussHistoryEmpty': 'No discussion history found',
    'oar.discussHistoryContinue': 'Continue',
    'oar.discussHistoryNew': 'New Discussion',
    'oar.discussRecovered': 'Discussion recovered from history',
    'oar.discussImport': 'Import',
    'oar.discussImportTitle': 'Import Discussion',
    'oar.discussImportDesc': 'Paste your existing discussion text and it will be saved as a history session',
    'oar.discussImportPlaceholder': 'Paste discussion text here...',
    'oar.discussImportConfirm': 'Import',
    'oar.discussSession': 'Session',
    'oar.discussSessionDate': 'Created',
    'oar.discussSessionMsgs': 'Messages',
    'oar.transcriptTitle': 'OA Full Discussion Record',
    'oar.transcriptNotice': 'This is the original discussion record and has not been rewritten by AI.',
    'oar.transcriptGeneratedAt': 'Exported at',
    'oar.transcriptContext': 'Initial Discussion Context',
    'oar.transcriptMessages': 'Discussion Messages',
    'oar.transcriptTime': 'Time',
    'oar.transcriptTimeUnknown': 'Not recorded',
    'oar.transcriptRoleSystem': 'System Context',
    'oar.transcriptRoleUser': 'User',
    'oar.transcriptRoleAssistant': 'AI Assistant',
    'oar.depthLabel': 'Depth:',
    'oar.depthShallow': 'Quick',
    'oar.depthMedium': 'Standard',
    'oar.depthDeep': 'Deep',
    'oar.pasteTitle': 'Paste Text',
    'oar.pasteTitlePlaceholder': 'Document title',
    'oar.pasteContentPlaceholder': 'Paste text content here...',
    'oar.pasteOATitle': 'Paste Office Action',
    'oar.pasteOADefaultTitle': 'Office Action',
    'oar.pasteRefTitle': 'Paste Reference Document',
    'oar.pasteRefDefaultTitle': 'Reference Document',
    'oar.myPatentDefaultTitle': 'My Patent',
    'oar.untitled': 'Untitled',
    'oar.historyLabel': 'Analysis History',
    'oar.amendTitle': 'Claim Amendment Assistant',
    'oar.amendBtn': '✏️ Amend Claims',
    'oar.checkAmendments': '🔍 Review Amendments',
    'oar.amendHint': 'Edit claims above then click "Review Amendments"',
    'oar.libTitle': 'Argument Library (Common Templates)',
    'oar.checklistTitle': 'Pre-filing Checklist',
    'oar.checklistProgress': 'completed',
    'oar.check1': 'Responded to each rejection ground',
    'oar.check2': 'Amendments do not exceed original scope (A33)',
    'oar.check3': 'Response cites specific passages from references',
    'oar.check4': 'Amendment includes inventive step argument (A22.3)',
    'oar.check5': 'Includes amendment explanation and replacement pages',
    'oar.check6': 'Format ready for filing or attorney review',
    'oar.argTitle': 'Argument Board',
    'oar.extractArgs': 'Extract Conclusions',
    'oar.extracting': 'Extracting...',
    'oar.argConfirmed': 'Confirmed',
    'oar.argPending': 'Needs Supplement',
    'oar.argRisk': 'Has Risk',
    'oar.argAdopt': 'Adopt',
    'oar.argReject': 'Reject',
    'oar.deadlineTitle': 'Deadline',
    'oar.deadlineLabel': 'OA Date:',
    'oar.showDiff': '📊 Show Diff',
    'oar.matrixTitle': 'Rejection Mapping',
    'oar.section1': 'Part 1: Claim Analysis',
    'oar.section2': 'Part 2: Examiner Rejection Logic',
    'oar.section3': 'Part 3: Feature Comparison Table',
    'oar.section4': 'Part 4: Claim-by-Claim Counter-Arguments',
    'oar.section5': 'Part 5: Response Draft',
    'oar.section5Pending': 'Pending discussion confirmation',
    'oar.discussDesc': 'Questions or suggestions about the analysis? Discuss with AI here',
    'oar.discussReady': 'AI analysis complete. Please review. Ask any questions here. Click the button below to generate the response letter once confirmed.',
    'oar.discussPlaceholder': 'Type your discussion...',
    'oar.discussSend': 'Send',
    'oar.discussYou': 'You',
    'oar.btnGenerateResponse': 'Generate Response Letter',
    'oar.btnGenerateReexam': 'Generate Reexamination Request',
    'oar.btnGenerateReexamReq': 'Generate Reexamination Request',
    'oar.btnGenerateReexamDecision': 'Generate Reexamination Decision Response',
    'oar.btnGenerateAdminLawsuit': 'Generate Admin Lawsuit Complaint',
    'oar.section5Reexam': 'Part 5: Reexamination Request Draft',
    'oar.section5ReexamDecision': 'Part 5: Reexamination Decision Response Draft',
    'oar.section5AdminLawsuit': 'Part 5: Admin Lawsuit Complaint Draft',
    'oar.generateHintReexam': 'Generate formal reexamination request after confirming analysis',
    'oar.generateHintReexamDecision': 'Generate formal reexamination decision response after confirming analysis',
    'oar.generateHintAdminLawsuit': 'Generate formal admin lawsuit complaint after confirming analysis',
    'oar.generateHint': 'Generate formal response after confirming the analysis',
    'oar.generating': 'Generating...',
    'oar.generated': 'Generated',
    'oar.generationQualityError': 'No usable response text was generated. Check whether the OA text is readable, then paste or correct the full OA text and try again.',
    'oar.analysisInfo': 'Analysis divided into {n} parts. Review each section, then use Part 5 to draft your formal response.',
    'oar.exportResponse': 'Export Response Draft',
    'oar.noResponseDraft': 'No response draft found',
    'oar.responseDraftTitle': 'Response Statement',
    'oar.responseDraftApplicant': 'Applicant',
    'oar.responseDraftDate': 'Date',
    'oar.responseDraftFilename': 'Response_Statement',
    // Common utility
    'common.upload': 'Upload',
    'common.paste': 'Paste',
    'common.cancel': 'Cancel',
    'common.confirm': 'OK',
    'common.copied': 'Copied',
    'common.thinking': 'Thinking...',
    'common.extracting': 'Extracting text...',
    'common.chars': ' chars',
    'common.viewOriginal': 'View Original',
    'common.remove': 'Remove',
    'common.info.patent': 'Patent No.',
    'common.info.applicant': 'Applicant',
    'common.info.inventor': 'Inventor',
    'common.info.filingDate': 'Filing Date',
    'common.info.pubDate': 'Publication Date',
    'common.info.grantDate': 'Grant Date',
    'common.info.country': 'Country/Region',
    'common.info.legalStatus': 'Legal Status',
    'common.info.basicInfo': 'Basic Information',
    'common.info.classification': 'Classification',
    // issue #16: previously hardcoded English
    'idea.chatNotFound': 'chat area not found',
    'idea.pdfExtractFailed': 'PDF extract failed',
    'idea.pdfUploadFailed': 'PDF upload failed',
    'idea.conceptNameDescRequired': 'concept name and description required',
    'idea.deleteMemoryConfirm': 'Delete this memory?',
    'idea.deleteFailed': 'Delete failed',
    'idea.reportBomPack': 'Engineering BOM Pack',
    'idea.exportBomXlsx': 'Export Excel BOM (.xlsx)',
    'idea.controlProtoTitle': '🎛️ Control Prototype & Response Curve',
    'idea.controlProtoBtn': 'Generate ST Control & Simulation',
    'idea.copyStCode': 'Copy ST Code',
    'idea.ftoTitle': '🛡️ Batch FTO Risk Scan & Design-Around',
    'idea.ftoRunBtn': 'Run Batch FTO Scan',
    'idea.exportProjectZip': 'Export Full Project (.zip)',
    'idea.latexTplCtexart': 'Chinese Journal (ctexart)',
    'idea.latexTplIeee': 'IEEE Journal (IEEEtran)',
    'idea.exportPaperLatex': 'Export Paper LaTeX (.zip)',
    'idea.exportPaperDocx': 'Export Paper Word (.docx)',
    'idea.claimTreeTitle': '🌳 Claim Tree Editor',
    'idea.claimAddBtn': '+ Add Claim',
    'idea.claimValidateBtn': '🩺 Validate Claims (Art. 26.4)',
    'idea.claimValidating': 'Validating...',
    'idea.claimNumberLabel': 'Claim #',
    'idea.claimTypeLabel': 'Type',
    'idea.claimTypeIndep': 'Independent',
    'idea.claimTypeDep': 'Dependent',
    'idea.claimParentLabel': 'Parent Claim',
    'idea.claimParentNone': 'None (Independent / Auto)',
    'idea.claimContentPlaceholder': 'Enter claim text (e.g., According to claim 1, wherein...)',
    'idea.claimSpecPlaceholder': 'Optional: paste specification/embodiment text (chunks_fts is also queried automatically)',
    'idea.claimSaveBtn': 'Save Claim',
    'idea.claimCancelBtn': 'Cancel',
    'idea.claimEditBtn': 'Edit',
    'idea.claimDeleteBtn': 'Delete',
    'idea.claimDeleteConfirm': 'Delete this claim node?',
    'idea.claimContentRequired': 'Claim number and content are required',
    'idea.claimSelectIdeaFirst': 'Please select or create a project first',
    'idea.claimPassBadge': '✅ Validation Passed (No syntax or Art. 26.4 defects)',
    'idea.claimFailBadge': '⚠️ Validation Issues Detected',
    'settings.backupDb': '💾 Backup Local Database',
    'settings.checkBackup': '🔍 Verify Backup Integrity',
    'idea.reportJournalDraft': 'Journal Manuscript Draft',
    'idea.generateFeatureCards': 'Auto-Extract Feature Cards',
    'idea.generatingFeatureCards': 'Extracting feature cards...',
    'idea.sendToCad': 'Send to FreeCAD',
    'idea.featureCardsGenerated': 'Feature cards generated',
    'idea.featureCardsGenFailed': 'Extraction failed',
    'idea.featureDiffCardA': 'Card A',
    'idea.featureDiffCardB': 'Card B',
    'idea.compareFeatureCards': 'Semantic Diff',
    'idea.comparingFeatureCards': 'Comparing...',
    'idea.featureDiffSelectTwo': 'Please select two different feature cards to compare',
    'idea.featureDiffType': 'Diff Type',
    'idea.featureDiffNovelty': 'Novelty Significance',
    'idea.featureDiffSignificant': 'Significant',
    'idea.featureDiffNotSignificant': 'Not significant',
    'idea.featureDiffEquivalence': 'Semantic Equivalence',
    'idea.featureDiffEquivalent': 'Semantically equivalent',
    'idea.featureDiffNotEquivalent': 'Substantively different',
    'idea.featureDiffFallbackUsed': '(Deterministic fallback)',
    'idea.featureDiffFailed': 'Comparison failed',
    'common.failed': 'Failed',
    'oar.pdfPreviewFailed': 'PDF preview failed',
    // ── 2026-11-15 issue #67 i18n completion: 99 key groups referenced by templates but defined in neither language ──
    'idea.exportConversation': 'Export conversation',
    'oa.deadline.reminder': 'OA Response Deadline Reminder',
    'oa.deadline.expired': '{days} days overdue',
    'oa.deadline.urgent': '{days} days remaining',
    'oa.adversarial.title': 'Multi-round Adversarial Deliberation',
    'oa.adversarial.start': 'Multi-round Adversarial Deliberation',
    'oa.adversarial.progress': 'Deliberating...',
    'oa.adversarial.rounds': 'Round',
    'oa.adversarial.examiner': 'Examiner Challenge',
    'oa.adversarial.agent': 'Agent Response',
    'oa.adversarial.confidence': 'Confidence',
    'oa.adversarial.converged': 'Converged',
    'oa.adversarial.notConverged': 'Not Fully Converged',
    'oa.adversarial.final': 'Final Response Draft',
    'oa.adversarial.copy': 'Copy Final Draft',
    'oa.adversarial.weakPoints': 'Remaining Risk Points',
    'oa.claimSim.title': 'Claim Amendment Simulator',
    'oa.claimSim.original': 'Original Claims',
    'oa.claimSim.modified': 'Modified Claims',
    'oa.claimSim.noModified': 'Please enter the modified claims',
    'oa.claimSim.loading': 'Simulating examination...',
    'oa.claimSim.simulate': 'Simulate Examination',
    'oa.claimSim.support': 'Specification Support',
    'oa.claimSim.novelty': 'Novelty',
    'oa.claimSim.inventiveness': 'Inventiveness',
    'oa.claimSim.scope': 'Protection Scope',
    'oa.claimSim.overall': 'Overall Assessment',
    'oa.claimSim.risk': 'Risk Level',
    'oa.claimSim.suggestions': 'Modification Suggestions',
    'oa.defense.btn': 'Counterparty-View Defense',
    'oa.defense.loading': 'Analyzing defense...',
    'oa.diff.title': 'First vs Second OA Comparison',
    'oa.diff.from': 'Round {n} analysis',
    'oa.diff.to': 'Round {n} analysis',
    'oa.diff.typeChange': 'Notice type change',
    'oa.diff.newReasons': 'New grounds of rejection',
    'oa.diff.overcome': 'Overcome issues',
    'oa.evidence.title': 'Evidence Center',
    'oa.evidence.btn': 'Auto-collect Evidence',
    'oa.visionFigure.btn': 'Figure Designator & Topology Check',
    'oa.visionFigure.loading': 'Checking figure topology...',
    'oa.visionFigure.title': 'Figure vs. Spec Topology Check',
    'oa.visionFigure.error': 'Figure check failed: ',
    'oa.matrix.btn': '3D Feature Matrix',
    'oa.matrix.title': 'Multi-Ref 3D Feature Matrix',
    'oa.exportWordKit.btn': 'Export Word Response Kit (.docx)',
    'oa.evidence.loading': 'Collecting evidence...',
    'oa.evidence.noData': 'Please fill in the patent text and OA text first',
    'oa.evidence.total': '{n} evidence items',
    'oa.evidence.avgRelevance': 'Avg. relevance',
    'oa.evidence.relevance': 'Relevance',
    'oa.evidence.useInResponse': 'Use in response',
    'oa.evidence.inserted': 'Inserted into response context',
    'oa.evidence.empty': 'No evidence yet',
    'oa.mechanism.title': 'Technical Mechanism Deep Analysis',
    'oa.panel.btn': 'Multi-role Consultation',
    'oa.panel.loading': '4-role consultation in progress...',
    'oa.panel.fail': 'Consultation failed',
    'oa.preview.btn': 'Examiner Pre-assessment',
    'oa.preview.loading': 'Pre-assessing examiner view...',
    'oa.preview.needResponse': 'Please generate the response text first',
    'oa.quality.btn': 'Quality Assessment',
    'oa.quality.title': 'Response Quality Assessment',
    'oa.quality.loading': 'Scoring...',
    'oa.quality.total': 'Total Score',
    'oa.quality.grade': 'Grade',
    'oa.quality.weaknesses': 'Weaknesses',
    'oa.quality.suggestions': 'Improvement Suggestions',
    'oa.quality.noResponse': 'Please generate the response text first',
    'oa.quality.parseFailed': 'Failed to parse a numeric score from the output',
    'oa.quality.scoreError': 'Scoring failed',
    'oa.refs.autoFetch': 'Auto-fetch References',
    'oa.refs.fetching': 'Fetching reference full texts...',
    'oa.refs.fetchSuccess': 'Fetched {count} document(s)',
    'oa.refs.fetchFail': 'Fetch failed, please upload manually',
    'oa.refs.notFound': 'Not found',
    'oa.strategy.btn': 'Smart Strategy Recommendation',
    'oa.strategy.loading': 'Recommending strategies...',
    'oa.strategy.noStrategy': 'No strategies found',
    'oa.strategy.notRecommended': 'Not recommended',
    'oa.strategy.priority': 'Priority',
    'oa.strategy.probability': 'Success Probability',
    'oa.strategy.reason': 'Rationale',
    'oa.strategy.select': 'Adopt this strategy',
    'oa.strategy.selected': 'Selected',
    'oar.discussAdd': 'Continue Discussion',
    'oar.importHint': 'Continue discussing to refine arguments; click the button below to generate the response when ready',
    'oar.importSuccess': 'Discussion restored',
    'oa.workflow.timeline': 'OA Response Timeline',
    'oa.workflow.newRound': 'New Round',
    'oa.workflow.empty': 'No OA response records yet',
    'oa.workflow.loading': 'Loading...',
    'oa.workflow.round': 'Round {n}',
    'oa.workflow.totalRounds': '{n} rounds in total',
    'oa.workflow.completed': '{n} completed',
    'oa.workflow.oaDate': 'OA Issue Date',
    'oa.workflow.responseDate': 'Response Date',
    'oa.workflow.strategy': 'Strategy Used',
    'oa.workflow.qualityScore': 'Quality Score',
    'oa.workflow.viewDetail': 'View Details',
    'oa.workflow.notes': 'Notes',
    'oa.workflow.result': 'Result',
    'oa.workflow.pending': 'Pending',
    'oa.workflow.accepted': 'Accepted',
    'oa.workflow.rejected': 'Rejected',
    'oa.workflow.partial': 'Partially Accepted',
    'oa.drift.btn': 'Multi-Round Drift',
    'oa.drift.title': 'Multi-Round OA Evolution Timeline & Estoppel Guard',
    'oa.drift.needCase': 'Please enter or load a patent / case ID first',
    'oa.drift.empty': 'No multi-round OA workflow records for this case yet. Click "New Round" to record rounds.',
    'oa.drift.acceptedTitle': 'Features Implicitly/Explicitly Accepted by Examiner (Do Not Alter/Weaken)',
    'oa.drift.newPriorArtTitle': 'Newly Introduced Prior Art (D3/D4) & New Rejection Grounds',
    'oa.drift.redlinesTitle': 'Estoppel & Historical Consistency Redlines (Must Not Contradict Prior Rounds)',
    'oa.drift.transitionsTitle': 'Round-to-Round Transition Diff',
    'oa.drift.noAccepted': 'No explicitly or implicitly accepted features detected yet',
    'oa.drift.noNewPriorArt': 'No newly introduced prior art or rejection grounds detected',
    'oa.drift.noRedlines': 'No prior-round estoppel constraints detected yet',
    // Home page
    'home.title': 'InnoForge',
    'home.subtitle': 'From Idea to Delivery · Grounded Evidence · Execution Plan · IP Protection',
    'home.step1': 'Describe Idea',
    'home.step2': 'AI Reasoning',
    'home.step3': 'Prior Art Research',
    'home.step4': 'Feasibility Report',
    'home.inputLabel': 'Describe your technical idea or innovation proposal',
    'home.inputPlaceholder': 'Example: A liquid-metal micro-loop thermal dissipation architecture for smartphones using Ga-In alloy...\n\nPaste text or drop reference files. More detail yields sharper verification.',
    'home.uploadHint': 'Drag & drop files here, or click to upload (PDF / Office / OFD / STEP·STL 3D / LaTeX / Image)',
    'home.sidebarMode': 'Workflow Mode',
    'home.modeChat': 'AI Co-Design',
    'home.modeChatShort': 'AI Co-Design',
    'home.modeChatDesc': 'Discuss with AI to refine technical features before verification',
    'home.modeChatHint': 'Discuss with AI first to structure claims and innovation points before running verification',
    'home.modeChatBtn': 'Start Discussion',
    'home.modeQuick': 'Quick Verify',
    'home.modeQuickDesc': '6-step rapid feasibility verification (~30s)',
    'home.modeQuickHint': 'Skip chat and run the 6-step rapid feasibility pipeline (~30s)',
    'home.modeDeep': 'Deep Research',
    'home.modeDeepDesc': '13-step end-to-end R&D & prior-art pipeline (~2-5 min)',
    'home.modeDeepHint': 'Skip chat and run the 13-step full R&D & prior-art pipeline (~2-5 min)',
    'home.historyBtn': 'History',
    'home.emptyHint': '⚠️ Please enter your technical idea/research topic or attach reference files before starting.',
    'home.expertSearcherTitle': '🔍 Patent & Paper Searcher',
    'home.expertSearcherDesc': 'Global patent + academic search, IPC noise filtering & CRAAP triangulation',
    'home.expertAnalystTitle': '🔬 Technical Analyst',
    'home.expertAnalystDesc': '4-tuple decomposition, 6D physics modeling & simulation deliverables',
    'home.expertAttorneyTitle': '⚖️ Patent Attorney',
    'home.expertAttorneyDesc': 'Anti-narrowing claim drafting, FTO workarounds & OA responses',
    'home.expertAcademicTitle': '🎓 Academic Paper Assistant',
    'home.expertAcademicDesc': 'Verified-DOI literature review, experiment design & novelty-lock guard',
    'home.recentTitle': 'Recent Projects',
    'home.recentViewAll': 'View all →',
    'home.quickFetchSummary': 'Quick Import Technical Document (Patent / Publication Number)',
    'home.quickFetchPlaceholder': 'Enter patent number (e.g. EP1234567, US10000000)',
    'home.quickFetchBtn': 'Fetch',
    'home.featIdeaTitle': '🧠 AI Feasibility Pipeline',
    'home.featIdeaDesc': 'Full-chain novelty scoring, evidence matrix, feature cards & engineering reports.',
    'home.featSearchTitle': '🔍 Patent & Prior-Art Search',
    'home.featSearchDesc': 'Online & local prior-art search with relevance ranking, stats & batch export.',
    'home.featCompareTitle': '⚖️ Comparison & FTO Analysis',
    'home.featCompareDesc': 'Feature-by-feature claim comparison, three-step inventiveness & FTO assessment.',
    'home.featOarTitle': '📝 Office Action & Review',
    'home.featOarDesc': 'Paste Office Action notices for structured rebuttal arguments, claim charts & DOCX export.',
    'home.workbenchTitle': 'Autonomous Workbenches',
    'home.workbenchSub': 'Each card works standalone · shared local knowledge vault',
    'home.clearDraft': 'Clear',
    'home.statusSearchOn': '✅ Online Search Configured',
    'home.statusSearchOff': 'ℹ️ Online Search Not Configured (Local DB Available)',
    'home.statusAiOkNamed': '✅ AI Ready ({name})',
    'home.statusAiOk': '✅ AI Service Configured',
    'home.statusAiErr': '⚠️ {names} (Service Unavailable) — Open Settings',
    'home.statusAiOff': '⚠️ AI Not Configured — Open Settings',
    'pageTitle.home': 'InnoForge R&D Workbench',
    'pageTitle.search': 'Prior-Art Search - InnoForge',
    'pageTitle.idea': 'Idea Analysis - InnoForge',
    'pageTitle.compare': 'Scheme Comparison - InnoForge',
    'pageTitle.oar': 'OA & Review Rebuttal - InnoForge',
    'pageTitle.ai': 'AI Assistant - InnoForge',
    'pageTitle.settings': 'Settings - InnoForge',
    // Compare page full parity
    'compare.myPatentLabel': 'My Patent / Technical Scheme',
    'compare.myPatentPlaceholder': 'Enter patent number or local ID (e.g. CN900000001A)',
    'compare.uploadBtn': '📎 Upload',
    'compare.pasteBtn': '📋 Paste Text',
    'compare.refLabel': 'Reference Documents',
    'compare.refPlaceholder': 'Reference {n} — patent number or ID',
    'compare.addRef': '+ Add Reference',
    'compare.autoFetchRef': '🔍 Auto-Fetch Cited / Similar Prior Art',
    'compare.oaLabel': 'Office Action Notice (Optional — for OA Response)',
    'compare.oaPlaceholder': 'Upload a file or paste Office Action text',
    'compare.btnGeneral': 'General Compare',
    'compare.btnInventive': 'Inventiveness (3-Step)',
    'compare.btnOa': 'OA Response Analysis',
    'compare.clearBtn': '🗑️ Clear All',
    'compare.discussHeader': '💬 AI Discussion — Based on Current Comparison',
    'compare.discussPlaceholder': 'Ask a follow-up question...',
    'compare.discussSend': 'Send',
    'compare.pasteModalTitle': 'Paste Document Text',
    'compare.pasteTitlePlaceholder': 'Document title (e.g. CN900000001A Specification)',
    'compare.pasteContentPlaceholder': 'Paste full patent claims, specification, or technical scheme text here...',
    'compare.cancel': 'Cancel',
    'compare.confirm': 'Confirm',
    'compare.historyTitle': '🕒 Recent Comparisons on This Page',
    'compare.historyClear': 'Clear History',
    'compare.historyEmpty': 'No saved comparisons yet. Completed analyses appear here automatically for one-click restore.',
    'compare.historyRestore': 'Restore',
    'compare.historyModeGeneral': 'General Compare',
    'compare.historyModeInventive': 'Inventiveness',
    'compare.historyModeOa': 'OA Response',
    // OA Response extra controls
    'oar.clearCaseBtn': '🗑️ Clear Case Inputs',
    'oar.historyEmpty': 'No saved OA analyses yet. Completed analyses appear here automatically for one-click review.',
    'oar.historyCount': '{n} records',
    'oar.currentClaimsLabel': 'Current Claims (Optional)',
    'oar.currentClaimsPlaceholder': 'Optional: paste the examined claim set to guard against improper scope broadening.',
    'oar.numeralCheckBtn': '🔢 Numeral Consistency Check',
    'oar.moreToolsSummary': '🧰 More Expert Verification & Simulation Tools (Multi-Role Panel / Examiner Preview / Claim Simulator / Import)',
    // AI Workbench extra controls
    'ai.clearChatBtn': '🗑️ Clear Chat',
    'ai.starterDrafting': '✍️ Anti-Narrowing Claim Audit',
    'ai.starterPhysics': '🔬 Physics & 3-5 Yr Evolution',
    'ai.starterClaims': '⚖️ Claim Scope & Design-Around',
    'ai.starterAcademic': '🎓 Literature Review & Paper Coach',
    'ai.sidebarSearchLabel': 'Search Options',
    'ai.sidebarRoleLabel': 'Role Preset',
    'ai.sidebarRoleHint': 'Choose a specialist role to tailor AI style and domain rigor',
    'ai.roleGeneral': 'General Assistant',
    'ai.roleDrafting': '✍️ Patent Drafting Coach (Anti-Narrowing)',
    'ai.roleAcademic': '🎓 Academic Paper Assistant (Verified DOI)',
    'ai.roleExaminer': 'Patent Examiner',
    'ai.roleOa': 'OA Response Expert',
    'ai.roleClaims': 'Claim Analyst',
    'ai.roleBrainstorm': 'Inventor Brainstorm',
    // Settings page full parity
    'settings.pageHeading': 'System Settings',
    'settings.backBtn': '← Back to Workspace',
    'settings.serpapiTitle': '🔑 SerpAPI Search (Multi-Key Rotation)',
    'settings.serpapiDesc': 'Configure multiple SerpAPI keys for automatic rotation beyond the 250/month quota. Falls back to local DB if unconfigured.',
    'settings.serpapiReg': 'Sign up at:',
    'settings.serpapiAddKey': '+ Add SerpAPI Key',
    'settings.saveBtn': 'Save',
    'settings.serpapiBalanceTitle': '📊 SerpAPI Balance / Usage',
    'settings.serpapiBalanceHint': 'Click Refresh to check quota...',
    'settings.serpapiBalanceRefresh': '🔄 Refresh Balance',
    'settings.agentTitle': '🤖 AI Search Orchestration (Queue #2)',
    'settings.aiConfigSuffix': 'Configuration',
    'settings.aiConfigDesc': 'Default AI provider used for patent analysis, idea verification, and comparisons.',
    'settings.aiProviderLabel': 'AI Provider',
    'settings.aiApiKeyLabel': 'API Key',
    'settings.aiApiKeyPlaceholder': 'Enter API Key',
    'settings.aiKeyLink': '→ Get API Key',
    'settings.aiBaseUrlLabel': 'API Base URL',
    'settings.aiModelDefaultLabel': 'Default AI Model',
    'settings.aiModelsQueryBtn': '🔍 Query Available Models',
    'settings.aiModelCustomLabel': 'Custom Model Name',
    'settings.aiModelCustomPlaceholder': 'Enter custom model ID manually',
    'settings.aiModelHint': 'Select a model or switch to custom input',
    'settings.aiModelExpertLabel': 'Expert Model (Deep Reasoning)',
    'settings.aiModelExpertCustomLabel': 'Custom Expert Model Name',
    'settings.aiModelExpertHint': 'Used for deep R&D pipelines, inventiveness analysis, and FTO checks',
    'settings.googleAuthTitle': '🔐 Google Advanced Auth (Higher Gemini Quota)',
    'settings.googleAuthDesc': 'Sign in with a Google account for higher rate limits and quotas than free API keys.',
    'settings.gcloudTitle': 'Option 1: gcloud CLI Auto-Detect',
    'settings.gcloudDetectBtn': '🔄 Detect gcloud Status',
    'settings.gcloudLoginBtn': '🔑 Sign in via gcloud CLI',
    'settings.oauthSummary': '⚙️ Option 2: Browser OAuth (Requires OAuth Consent Screen)',
    'settings.oauthSaveBtn': 'Save Credentials',
    'settings.geminiCliTitle': 'Option 3: Gemini CLI Subprocess Mode',
    'settings.geminiCliDetectBtn': '🔄 Detect Gemini CLI',
    'settings.geminiCliEnable': 'Enable Gemini CLI Mode',
    'settings.statusTitle': 'ℹ️ Current Configuration Status',
    'settings.budgetTitle': '🛡️ AI Call & Token Hard Circuit Breaker',
    'settings.budgetDesc': 'Prevents runaway loops from exhausting API quotas. Set 0 for unlimited; hard-blocks requests once reached.',
    'settings.budgetDailyCalls': 'Daily Call Limit (calls/day)',
    'settings.budgetDailyTokens': 'Daily Token Limit (tokens/day)',
    'settings.budgetIdeaTokens': 'Per-Idea Token Limit (tokens/idea)',
    'settings.budgetSaveBtn': 'Save Breaker Limits',
    'settings.routerTitle': '🧭 4-Role AI Model Router',
    'settings.routerDesc': 'Backend routes tasks across Fast, Strong Reasoning, Multimodal Vision, and Strict JSON channels.',
    // Idea workbench full EN/ZH parity
    'idea.historyToggle': '📂 History',
    'idea.homeLink': 'Home',
    'idea.newBtn': '+ New',
    'idea.modeLabel': 'Mode:',
    'idea.modeQuick': 'Quick Verify',
    'idea.modeDeep': 'Deep Research',
    'idea.modeDeepHint': '13-step pipeline + multi-angle AI analysis',
    'idea.decomposeBtn': '🧩 4-Tuple Decompose',
    'idea.quadTitle': '🧩 Problem 4-Tuple (Refine Core Focus Before Search)',
    'idea.quadObjLabel': '1. Core Technical Object',
    'idea.quadTargetLabel': '2. Quantitative Target Effect',
    'idea.quadConstraintsLabel': '3. Engineering Constraints (semicolon-separated)',
    'idea.quadContradictionLabel': '4. Core Physical Contradiction',
    'idea.quadApplyBtn': '✅ Apply to Description',
    'idea.quadCloseBtn': 'Collapse',
    'idea.tabOverview': '📊 Overview',
    'idea.tabEvidence': '🔍 Evidence',
    'idea.tabFeatures': '🧩 Feature Cards',
    'idea.tabClaims': '🌳 Claim Tree',
    'idea.tabFindings': '🔑 Findings',
    'idea.tabMemory': '🧠 Memory',
    'idea.tabChat': '💬 Discuss',
    'idea.tabReport': '📄 Report',
    'idea.tabVersions': '📜 Versions',
    'idea.headingEvidence': '🔗 Evidence Chain',
    'idea.headingFeatures': '🧩 Feature Cards',
    'idea.headingFindings': '🔑 Key Findings',
    'idea.headingReport': '📄 Report',
    'idea.reportFull': 'Full Report',
    'idea.reportTechnical': 'Technical',
    'idea.reportPatent': '⚖️ Patent Attorney',
    'idea.reportExecutive': 'Executive',
    'idea.reportPlaceholder': 'Run analysis to view report',
    'idea.reportOpenNewTab': 'Open in New Tab',
    'idea.searchResultsTitle': '🔎 Search Results',
    'idea.webResultsCount': 'Web Results ({count})',
    'idea.patentResultsCount': 'Patent Results ({count})',
    'idea.stageBreakdown': 'Stage-1 lexical/online: {stage1} · Stage-2 citation/co-IPC snowball: {snowball}',
    'idea.sourceSnowball': 'Stage-2 Snowball',
    'idea.sourceLocalDb': 'Local Vault',
    'idea.sourceOnline': 'Online Patent',
    'idea.snowballSectionTitle': '🕸️ Stage-2 Citation / Family / Co-IPC Snowball ({count})',
    'idea.stage1SectionTitle': '📋 Stage-1 Lexical & Online Patent Hits ({count})',
    'idea.openPatentLink': 'Open Patent ↗',
    'idea.lastErrorReason': 'Failure reason: ',
    'auth.lockedTitle': '🔒 Access-token protection is enabled and data APIs were rejected (your history is still safely stored in the local database).',
    'auth.tokenPlaceholder': 'Paste access token',
    'auth.unlockBtn': 'Unlock for 30 days',
    'auth.dismiss': 'Dismiss',
    // Patent Detail extra EN/ZH parity
    'detail.loadFullBtn': '📄 Load Full Text',
    'detail.viewOriginalPdfBtn': '📑 Original PDF',
    'detail.printPdfBtn': '🖨️ Print / Save PDF',
    'detail.compareBtn': '⚖️ Compare',
    'detail.collectBtn': '⭐ Save',
    'detail.addTagPlaceholder': 'Add tag...',
    'detail.tabDrawings': '📐 Drawings',
    'detail.analyzeClaimsBtn': '🔍 Analyze Claims',
    'detail.drawingsPlaceholder': 'Load full text to view drawings',
    'detail.uploadPickBtn': '📎 Select Files (Multi)',
    'detail.uploadClearBtn': 'Clear Selected',
    'detail.legalActive': 'Active (Granted)',
    'detail.legalPending': 'Pending Examination',
    'detail.legalExpired': 'Expired / Lapsed',
    'detail.legalRejected': 'Rejected / Withdrawn',
    'detail.legalUnknown': 'Unknown',
    'detail.cnipaMissingHint': 'This patent is not yet indexed on Google Patents. Open its CNIPA detail page and clip with the extension, or upload its PDF/OFD file directly:',
    'detail.openCnipaFullBtn': '🏛️ Open CNIPA for Full Text (Number Copied)',
    'detail.uploadFullBtn': '📤 Upload Full-Text PDF/OFD',
    'detail.uploadingFull': '⏳ Parsing and merging full text...',
    'detail.uploadFullDone': '✅ Full text merged into local DB. Reloading...',
    'detail.uploadFullFail': 'Upload did not extract matching patent text',
    // CNIPA Companion Search & Clipper
    'cnipa.toolbarBtn': '🏛️ CNIPA Direct / Clip',
    'cnipa.panelTitle': '🏛️ CNIPA Self-Login Search Helper & Companion Clipper',
    'cnipa.closeBtn': 'Close',
    'cnipa.partATitle': 'Part A: Standard CNIPA Query + Export Table Import',
    'cnipa.partADesc': 'Sign in with your own CNIPA account in your browser. InnoForge converts your filters above into CNIPA syntax, and bulk exports drop into the importer below.',
    'cnipa.pssLabel': 'CNIPA Command Syntax (pss-system):',
    'cnipa.cnLabel': 'CNIPA Chinese Field Syntax:',
    'cnipa.syncBtn': '🔄 Sync Filters Above',
    'cnipa.copyPssBtn': '📋 Copy Command',
    'cnipa.copyCnBtn': '📋 Copy Chinese',
    'cnipa.openAdvancedBtn': '🔗 Open CNIPA Advanced Search',
    'cnipa.openCommandBtn': '🔗 Open CNIPA Command Search',
    'cnipa.openEpubBtn': '🔗 Open CNIPA Gazette (epub)',
    'cnipa.jumpBulkBtn': '📥 Import CNIPA Export Table',
    'cnipa.partBTitle': 'Part B: Chrome/Edge Companion Clipper Extension',
    'cnipa.partBDesc': 'Install once: while browsing CNIPA with your own account, click "📥 Clip to InnoForge" to save metadata, abstract, claims, and legal status directly to local DB.',
    'cnipa.downloadZipBtn': '📦 Download Extension (.zip)',
    'cnipa.copyOriginBtn': '📋 Copy Server URL',
    'cnipa.installSteps': '1) Unzip archive; 2) Open chrome://extensions or edge://extensions, enable Developer Mode → Load unpacked; 3) Click Test Connection in popup.',
    'cnipa.copiedExpr': '✅ Query expression copied. Paste into CNIPA search box.',
    'cnipa.openedAndCopied': '✅ Copied expression and opened CNIPA in a new tab.',
    'cnipa.openedOnly': '🔗 Opened CNIPA official page (fill filters above first to auto-build query).',
    'cnipa.copiedOrigin': '✅ Copied local server URL: ',
    'cnipa.copyFailed': '⚠️ Clipboard blocked by browser; please copy manually.',
    'cnipa.queryBuilding': '⏳ Building CNIPA query expression...',
    'cnipa.queryReady': '✅ CNIPA query synced with filters above.'
  }
};

const I18N_LANG_KEY = 'innoforge_ui_lang';
let i18nLang = localStorage.getItem(I18N_LANG_KEY) || 'zh';

function t(key, vars) {
  const dict = I18N_COMMON[i18nLang] || I18N_COMMON.zh;
  let value = dict[key] || key;
  if (vars) {
    Object.keys(vars).forEach(function(k) {
      value = value.replace(new RegExp('\\{' + k + '\\}', 'g'), String(vars[k]));
    });
  }
  return value;
}

function setI18nLang(lang) {
  i18nLang = (lang === 'en') ? 'en' : 'zh';
  localStorage.setItem(I18N_LANG_KEY, i18nLang);
  applyI18nCommon();
  // Notify page-specific hooks
  if (window._onI18nLangChange) {
    window._onI18nLangChange.forEach(function(fn) { fn(); });
  }
}

function applyI18nCommon() {
  document.documentElement.lang = i18nLang === 'zh' ? 'zh-CN' : 'en';
  document.querySelectorAll('[data-i18n]').forEach(function(el) {
    if (el.childElementCount === 0) {
      var key = el.getAttribute('data-i18n');
      var translated = t(key);
      if (translated !== key) { el.textContent = translated; }
    }
  });
  document.querySelectorAll('[data-i18n-placeholder]').forEach(function(el) {
    var key = el.getAttribute('data-i18n-placeholder');
    var translated = t(key);
    if (translated !== key) { el.placeholder = translated; }
  });
  document.querySelectorAll('[data-i18n-title]').forEach(function(el) {
    var key = el.getAttribute('data-i18n-title');
    var translated = t(key);
    if (translated !== key) { el.title = translated; }
  });
  var sw = document.getElementById('lang-switch');
  if (sw) sw.value = i18nLang;
  var msw = document.getElementById('mobile-lang-switch');
  if (msw) msw.value = i18nLang;
  if (_activePage) {
    var titleKey = 'pageTitle.' + _activePage;
    var localizedTitle = t(titleKey);
    if (localizedTitle && localizedTitle !== titleKey) {
      document.title = localizedTitle;
    } else if (_activePage === 'detail' && document.title) {
      document.title = i18nLang === 'en'
        ? document.title.replace(/ - 创研台$/, ' - InnoForge')
        : document.title.replace(/ - InnoForge$/, ' - 创研台');
    }
  }
}

// activePage is stored globally for renderSidebar to use
var _activePage = '';
function renderNavbar(activePage) {
  _activePage = activePage;
  var nav = document.getElementById('global-nav');
  if (nav) nav.style.display = 'none';
}

// 导航图标（内联 SVG，随 currentColor 变色）
var _NAV_ICONS = {
  home: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M2.5 7.5 8 3l5.5 4.5V13a1.5 1.5 0 0 1-1.5 1.5H4A1.5 1.5 0 0 1 2.5 13Z"/><path d="M6.5 14.5v-4h3v4"/></svg>',
  idea: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M8 1.5a4.5 4.5 0 0 0-2.6 8.2c.5.4.9 1 .9 1.6v.2a1 1 0 0 0 1 1h1.4a1 1 0 0 0 1-1v-.2c0-.6.4-1.2.9-1.6A4.5 4.5 0 0 0 8 1.5Z"/><path d="M6.5 13.5h3M7.5 11v2.5"/></svg>',
  search: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="7" cy="7" r="4.5"/><path d="m10.5 10.5 3.5 3.5"/></svg>',
  compare: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><rect x="1.5" y="2.5" width="5.5" height="9" rx="1"/><rect x="9" y="2.5" width="5.5" height="9" rx="1"/><path d="M4.25 14v-2.5M11.75 14v-2.5"/></svg>',
  oar: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M4 1.5h4.5L12 5v9a.5.5 0 0 1-.5.5h-7A.5.5 0 0 1 4 14Z"/><path d="M8.5 1.5V5H12M6 9.5h4M6 11.5h2.5"/></svg>',
  ai: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M2 3.5A1.5 1.5 0 0 1 3.5 2h9A1.5 1.5 0 0 1 14 3.5V9a1.5 1.5 0 0 1-1.5 1.5H7l-3.2 2.7V10.5H3.5A1.5 1.5 0 0 1 2 9Z"/><path d="M5.5 6h5M5.5 8h3"/></svg>',
  attorney: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2v11.5M4.5 13.5h7M3 5.5h10"/><path d="M3 5.5 1.7 9a2 2 0 0 0 2.6 0L3 5.5ZM13 5.5 11.7 9a2 2 0 0 0 2.6 0L13 5.5Z"/></svg>',
  academic: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M1.5 6 8 3l6.5 3L8 9 1.5 6Z"/><path d="M4 7.5v3.5c0 1 1.8 2 4 2s4-1 4-2V7.5"/><path d="M14.5 6v4"/></svg>',
  settings: '<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="8" cy="8" r="2.3"/><path d="M8 1.8v1.6M8 12.6v1.6M1.8 8h1.6M12.6 8h1.6M3.6 3.6l1.1 1.1M11.3 11.3l1.1 1.1M12.4 3.6l-1.1 1.1M4.7 11.3l-1.1 1.1"/></svg>'
};

// Render right sidebar: brand + navigation + specialist roles + language switch + page-specific controls
function renderSidebar(extraHtml) {
  var el = document.getElementById('page-sidebar');
  if (!el) return;
  var fromPath = location.pathname + location.search;
  var currentRole = '';
  try { currentRole = new URLSearchParams(location.search).get('role') || ''; } catch (e) {}
  var links = [
    { href: '/', key: 'nav.home', tip: 'nav.tip.home', id: 'home', icon: 'home' },
    { href: '/idea', key: 'nav.idea', tip: 'nav.tip.idea', id: 'idea', icon: 'idea' },
    { href: '/search', key: 'nav.search', tip: 'nav.tip.search', id: 'search', icon: 'search' },
    { href: '/compare', key: 'nav.compare', tip: 'nav.tip.compare', id: 'compare', icon: 'compare' },
    { href: '/oa-response', key: 'nav.oar', tip: 'nav.tip.oar', id: 'oar', icon: 'oar' },
    { href: '/ai', key: 'nav.ai', tip: 'nav.tip.ai', id: 'ai', icon: 'ai' },
    { href: '/settings?from=' + encodeURIComponent(fromPath), key: 'nav.settings', tip: 'nav.tip.settings', id: 'settings', icon: 'settings' }
  ];
  var specialistLinks = [
    { href: '/ai?role=patent_drafting_coach', key: 'nav.patentCoach', tip: 'nav.tip.patentCoach', role: 'patent_drafting_coach', icon: 'attorney' },
    { href: '/ai?role=academic_paper_assistant', key: 'nav.academicCoach', tip: 'nav.tip.academicCoach', role: 'academic_paper_assistant', icon: 'academic' }
  ];
  // Brand
  var html = '<div class="sidebar-brand">'
    + '<div class="brand-mark">IF</div>'
    + '<div><div class="brand-name">InnoForge</div>'
    + '<span class="brand-sub" data-i18n="sidebar.brandSub">' + t('sidebar.brandSub') + '</span></div>'
    + '</div>';
  // Navigation section
  html += '<div class="sidebar-section">';
  html += '<div class="sidebar-label" data-i18n="sidebar.nav">' + t('sidebar.nav') + '</div>';
  html += '<div class="sidebar-nav">';
  // patent_detail 页无独立导航项，映射到「搜索」保持激活态；若在预设专家角色下则高亮对应专家项
  var isSpecialistActive = _activePage === 'ai' && (currentRole === 'patent_drafting_coach' || currentRole === 'academic_paper_assistant');
  var activeId = (_activePage === 'detail') ? 'search' : (isSpecialistActive ? '' : _activePage);
  for (let i = 0; i < links.length; i++) {
    var cls = (links[i].id === activeId) ? ' class="active"' : '';
    html += '<a href="' + links[i].href + '"' + cls + ' data-i18n-title="' + links[i].tip + '" title="' + t(links[i].tip) + '">'
      + _NAV_ICONS[links[i].icon] + '<span data-i18n="' + links[i].key + '">' + t(links[i].key) + '</span></a>';
  }
  html += '</div></div>';
  // Specialists quick-launch section (available from every page)
  html += '<div class="sidebar-section">';
  html += '<div class="sidebar-label" data-i18n="sidebar.specialists">' + t('sidebar.specialists') + '</div>';
  html += '<div class="sidebar-nav">';
  for (let s = 0; s < specialistLinks.length; s++) {
    var sCls = (isSpecialistActive && currentRole === specialistLinks[s].role) ? ' class="active"' : '';
    html += '<a href="' + specialistLinks[s].href + '"' + sCls + ' data-i18n-title="' + specialistLinks[s].tip + '" title="' + t(specialistLinks[s].tip) + '">'
      + _NAV_ICONS[specialistLinks[s].icon] + '<span data-i18n="' + specialistLinks[s].key + '">' + t(specialistLinks[s].key) + '</span></a>';
  }
  html += '</div></div>';
  // Language section
  html += '<div class="sidebar-section">';
  html += '<div class="sidebar-label" data-i18n="sidebar.lang">' + t('sidebar.lang') + '</div>';
  html += '<select onchange="setI18nLang(this.value)" id="lang-switch">';
  html += '<option value="zh"' + (i18nLang === 'zh' ? ' selected' : '') + '>中文</option>';
  html += '<option value="en"' + (i18nLang === 'en' ? ' selected' : '') + '>EN</option>';
  html += '</select>';
  html += '</div>';
  if (extraHtml) html += extraHtml;
  el.innerHTML = DOMPurify.sanitize(html, { ADD_ATTR: ['onchange', 'onclick'] });
  // 显式绑定语言切换事件，防止任何页面 DOMPurify 策略拦截内联 onchange
  var langSel = document.getElementById('lang-switch');
  if (langSel) {
    langSel.addEventListener('change', function() { setI18nLang(this.value); });
  }
  // 窄屏/移动端（<=900px）全局顶栏导航回退：确保用户随时可切回首页、/ai、/settings 等页面
  if (!document.getElementById('mobile-top-nav')) {
    var topNav = document.createElement('nav');
    topNav.id = 'mobile-top-nav';
    topNav.className = 'mobile-top-nav';
    var brandSpan = document.createElement('a');
    brandSpan.href = '/';
    brandSpan.className = 'mobile-top-brand';
    brandSpan.textContent = 'InnoForge';
    topNav.appendChild(brandSpan);
    const linksWrap = document.createElement('div');
    linksWrap.className = 'mobile-top-links';
    linksWrap.style.cssText = 'display:flex;gap:4px 6px;align-items:center;flex:1;flex-wrap:wrap;min-width:0;';
    for (let j = 0; j < links.length; j++) {
      var a = document.createElement('a');
      a.href = links[j].href;
      if (links[j].id === activeId) a.className = 'active';
      a.setAttribute('data-i18n', links[j].key);
      a.textContent = t(links[j].key);
      linksWrap.appendChild(a);
    }
    topNav.appendChild(linksWrap);
    var mobLang = document.createElement('select');
    mobLang.id = 'mobile-lang-switch';
    mobLang.style.cssText = 'width:auto;max-width:74px;min-width:56px;flex:0 0 auto;white-space:nowrap;background:#161b22;color:#c9d1d9;border:1px solid #30363d;border-radius:6px;padding:3px 6px;font-size:12px;cursor:pointer;';
    var optZh = document.createElement('option');
    optZh.value = 'zh';
    optZh.textContent = '中文';
    optZh.selected = i18nLang === 'zh';
    var optEn = document.createElement('option');
    optEn.value = 'en';
    optEn.textContent = 'EN';
    optEn.selected = i18nLang === 'en';
    mobLang.appendChild(optZh);
    mobLang.appendChild(optEn);
    mobLang.addEventListener('change', function() { setI18nLang(mobLang.value); });
    topNav.appendChild(mobLang);
    document.body.insertBefore(topNav, document.body.firstChild);
  }
  // 异步加载版本号显示在侧边栏底部
  if (!window.__versionLoaded) {
    window.__versionLoaded = true;
    fetch('/api/version').then(function(r) { return r.json(); }).then(function(d) {
      if (d.version) {
        var s = document.getElementById('page-sidebar');
        if (s) {
          var v = document.createElement('div');
          v.style.cssText = 'position:absolute;bottom:8px;left:0;right:0;text-align:center;color:#8b949e;font-size:12px;pointer-events:none;';
          v.textContent = 'v' + d.version;
          s.appendChild(v);
        }
      }
    }).catch(function() {});
  }
}

// Terminal-style chat history: ↑↓ keys recall previously sent messages.
// ArrowUp is only hijacked when the caret is on the first line (or a single-line
// input); ArrowDown only when on the last line. Returns { push(text) } used to
// record each sent message. State is keyed per inputId so each page/panel keeps
// its own independent history.
function initChatHistory(inputId) {
  if (!window.__chatHistoryStore) window.__chatHistoryStore = {};
  if (!window.__chatHistoryStore[inputId]) {
    window.__chatHistoryStore[inputId] = { history: [], idx: -1, saved: '' };
  }
  var store = window.__chatHistoryStore[inputId];
  var input = document.getElementById(inputId);
  if (!input) return { push: function() {} };
  if (input._chatHistoryListener) {
    input.removeEventListener('keydown', input._chatHistoryListener);
  }
  function handler(e) {
    var singleLine = input.tagName === 'INPUT' && input.type === 'text';
    if (e.key === 'ArrowUp') {
      if (singleLine || input.selectionStart === 0) {
        e.preventDefault();
        if (store.idx === -1) store.saved = input.value;
        if (store.idx < store.history.length - 1) {
          store.idx++;
          input.value = store.history[store.history.length - 1 - store.idx];
          let len = input.value.length;
          input.setSelectionRange(len, len);
        }
      }
    } else if (e.key === 'ArrowDown') {
      var atEnd = singleLine || input.selectionStart === input.value.length;
      if (atEnd) {
        e.preventDefault();
        if (store.idx > 0) {
          store.idx--;
          input.value = store.history[store.history.length - 1 - store.idx];
          let len = input.value.length;
          input.setSelectionRange(len, len);
        } else if (store.idx === 0) {
          store.idx = -1;
          input.value = store.saved;
          let len = input.value.length;
          input.setSelectionRange(len, len);
        }
      }
    }
  }
  input.addEventListener('keydown', handler);
  input._chatHistoryListener = handler;
  return {
    push: function(text) {
      if (!text || !text.trim()) return;
      store.history.push(text.trim());
      store.idx = -1;
      store.saved = '';
    }
  };
}

// Chat queue insert: messages typed while AI is responding are queued and
// auto-sent when the current response finishes. Returns { enqueue, dequeue, size }.
// A visual badge shows the number of queued messages.
function initChatQueue(inputId) {
  if (!window.__chatQueueStore) window.__chatQueueStore = {};
  if (!window.__chatQueueStore[inputId]) {
    window.__chatQueueStore[inputId] = { queue: [] };
  }
  var store = window.__chatQueueStore[inputId];
  return {
    enqueue: function(item) {
      store.queue.push(item);
      updateQueueBadge(inputId, store.queue.length);
    },
    dequeue: function() {
      var item = store.queue.shift();
      updateQueueBadge(inputId, store.queue.length);
      return item;
    },
    size: function() { return store.queue.length; },
    clear: function() { store.queue = []; updateQueueBadge(inputId, 0); }
  };
}

function updateQueueBadge(inputId, count) {
  var badge = document.getElementById(inputId + '-queue-badge');
  if (!badge) {
    var input = document.getElementById(inputId);
    if (!input) return;
    badge = document.createElement('span');
    badge.id = inputId + '-queue-badge';
    badge.style.cssText = 'position:absolute;top:-8px;right:-8px;background:#f0883e;color:#fff;border-radius:10px;padding:1px 6px;font-size:11px;font-weight:bold;min-width:16px;text-align:center;z-index:10;display:none;';
    var parent = input.parentNode;
    if (parent && getComputedStyle(parent).position === 'static') {
      parent.style.position = 'relative';
    }
    if (parent) parent.appendChild(badge);
  }
  badge.style.display = count > 0 ? '' : 'none';
  badge.textContent = count > 99 ? '99+' : String(count);
}

// Apply i18n on page load
document.addEventListener('DOMContentLoaded', function() { applyI18nCommon(); });

// Global DOMPurify safety guard — must run before any page code that calls DOMPurify.sanitize()
// This ensures purify.min.js loading failure never crashes any page.
if (typeof DOMPurify === 'undefined' || typeof DOMPurify.sanitize !== 'function') {
    window.DOMPurify = { sanitize: function(html) {
        return html.replace(/<script\b[^<]*(?:(?!<\/script>)<[^<]*)*<\/script>/gi, '')
                   .replace(/on\w+="[^"]*"/gi, '').replace(/on\w+='[^']*'/gi, '');
    }};
}

// Global JS error barrier — catch runtime errors and show a visible banner
// Prevents silent page death where errors cause buttons/functions to not respond.
(function() {
    var banner = null;
    function showError(msg) {
        if (!banner) {
            banner = document.createElement('div');
            banner.id = 'js-error-banner';
            banner.style.cssText = 'position:fixed;top:0;left:0;right:0;z-index:99999;background:#f85149;color:#fff;padding:8px 16px;font-size:13px;font-family:sans-serif;text-align:center;display:none;cursor:pointer;';
            banner.onclick = function() { this.style.display = 'none'; };
            document.body && document.body.appendChild(banner);
        }
        if (banner) {
            banner.textContent = '⚠ ' + msg;
            banner.style.display = '';
        }
    }
    window.addEventListener('error', function(e) {
        var msg = e.message || '';
        // Suppress noisy but harmless errors from third-party libs
        if (msg.includes('ResizeObserver') || msg.includes('ResizeObserver loop')) return;
        if (msg.includes('purify.min.js')) return; // UMD wrapper harmless warning
        if (msg.includes('updatePdfFileList')) return; // search page init order
        showError(msg.length > 120 ? msg.substring(0, 120) + '...' : msg);
    });
})();

// Zero-dependency LaTeX-to-readable-Unicode helper shared across /idea, /ai, /patent
function formatReadableLatex(raw) {
    if (!raw) return '';
    const convertExpr = function(expr) {
        let out = String(expr || '').trim();
        for (let pass = 0; pass < 2; pass++) {
            out = out.replace(/\\frac\{([^{}]+)\}\{([^{}]+)\}/g, '($1)/($2)');
            out = out.replace(/\\sqrt\{([^{}]+)\}/g, '√($1)');
            out = out.replace(/\\text\{([^{}]*)\}/g, '$1');
            out = out.replace(/\\mathrm\{([^{}]*)\}/g, '$1');
        }
        return out
            .replace(/\\rightarrow|\\to\b/g, '→')
            .replace(/\\leftarrow/g, '←')
            .replace(/\\leftrightarrow/g, '↔')
            .replace(/\\geq|\\ge\b/g, '≥')
            .replace(/\\leq|\\le\b/g, '≤')
            .replace(/\\approx/g, '≈')
            .replace(/\\neq|\\ne\b/g, '≠')
            .replace(/\\times/g, '×')
            .replace(/\\cdot/g, '·')
            .replace(/\\pm/g, '±')
            .replace(/\\alpha/g, 'α')
            .replace(/\\beta/g, 'β')
            .replace(/\\gamma/g, 'γ')
            .replace(/\\Delta/g, 'Δ')
            .replace(/\\delta/g, 'δ')
            .replace(/\\eta/g, 'η')
            .replace(/\\mu/g, 'μ')
            .replace(/\\pi/g, 'π')
            .replace(/\\rho/g, 'ρ')
            .replace(/\\sigma/g, 'σ')
            .replace(/\\omega/g, 'ω')
            .replace(/\^\{\\circ\}\s*C|\^\\circ\s*C/g, '°C')
            .replace(/\^\{\\circ\}|\^\\circ/g, '°')
            .replace(/CO_\{?2\}?/g, 'CO₂')
            .replace(/H_\{?2\}?O/g, 'H₂O')
            .replace(/O_\{?2\}?/g, 'O₂')
            .replace(/NO_\{?x\}?/g, 'NOₓ')
            .replace(/Nm\^\{?3\}?/g, 'Nm³')
            .replace(/m\^\{?3\}?/g, 'm³')
            .replace(/m\^\{?2\}?/g, 'm²')
            .replace(/\^\{([^}]+)\}/g, '^$1')
            .replace(/_\{([^}]+)\}/g, '_$1')
            .replace(/\\%/g, '%')
            .replace(/\\[,;! ]/g, ' ')
            .replace(/\\/g, '')
            .replace(/\s{2,}/g, ' ')
            .trim();
    };
    return String(raw)
        .replace(/\$\$([\s\S]{1,300}?)\$\$/g, function(_, expr) { return convertExpr(expr); })
        .replace(/\\\[([\s\S]{1,300}?)\\\]/g, function(_, expr) { return convertExpr(expr); })
        .replace(/\\\(((?:(?!\\\))[^\n]){1,260}?)\\\)/g, function(_, expr) { return convertExpr(expr); })
        .replace(/\$([^$\n]{1,180}?)\$/g, function(full, expr) {
            if (/^\d+(?:[.,]\d+)?$/.test(expr.trim())) return full;
            return convertExpr(expr);
        });
}
if (typeof window !== 'undefined') {
    window.formatReadableLatex = formatReadableLatex;
}

// Global 401 unlock banner — when the server runs with access-token protection (non-loopback bind)
// and the session cookie is missing/expired, every /api/ call returns 401 and pages look empty
// ("history lost"). Detect it once and offer a one-click unlock that re-seeds the cookie via ?token=.
(function() {
    if (typeof window === 'undefined' || typeof window.fetch !== 'function') return;
    var nativeFetch = window.fetch.bind(window);
    var shown = false;
    function tr(key, fallback) {
        try {
            var v = typeof t === 'function' ? t(key) : '';
            return v && v !== key ? v : fallback;
        } catch { return fallback; }
    }
    function isSameOriginApi(input) {
        try {
            var raw = typeof input === 'string' ? input : (input && input.url) || '';
            var u = new URL(raw, window.location.href);
            return u.origin === window.location.origin && u.pathname.indexOf('/api/') === 0;
        } catch { return false; }
    }
    function showUnlockBanner() {
        if (shown || !document.body) return;
        shown = true;
        var bar = document.createElement('div');
        bar.id = 'auth-unlock-banner';
        bar.setAttribute('role', 'alert');
        bar.style.cssText = 'position:fixed;top:0;left:0;right:0;z-index:100000;background:#9e6a03;color:#fff;padding:8px 16px;font-size:13px;font-family:sans-serif;display:flex;gap:8px;align-items:center;justify-content:center;flex-wrap:wrap;';
        var msg = document.createElement('span');
        msg.textContent = tr('auth.lockedTitle', '🔒 Access token required');
        var form = document.createElement('form');
        form.style.cssText = 'display:flex;gap:6px;align-items:center;margin:0;';
        var inp = document.createElement('input');
        inp.type = 'password';
        inp.autocomplete = 'off';
        inp.placeholder = tr('auth.tokenPlaceholder', 'Access token');
        inp.style.cssText = 'padding:4px 8px;border-radius:4px;border:1px solid #d29922;background:#0d1117;color:#c9d1d9;min-width:220px;';
        var btn = document.createElement('button');
        btn.type = 'submit';
        btn.textContent = tr('auth.unlockBtn', 'Unlock');
        btn.style.cssText = 'padding:4px 12px;border-radius:4px;border:none;background:#238636;color:#fff;cursor:pointer;font-weight:600;';
        var close = document.createElement('button');
        close.type = 'button';
        close.textContent = tr('auth.dismiss', 'Dismiss');
        close.style.cssText = 'padding:4px 10px;border-radius:4px;border:1px solid #fff6;background:transparent;color:#fff;cursor:pointer;';
        close.addEventListener('click', function() { bar.remove(); });
        form.addEventListener('submit', function(ev) {
            ev.preventDefault();
            var tok = inp.value.trim();
            if (!tok) return;
            var params = new URLSearchParams(window.location.search);
            params.set('token', tok);
            // 服务端校验通过后种下 30 天 HttpOnly Cookie 并 302 剥离 URL 中的 token
            window.location.href = window.location.pathname + '?' + params.toString();
        });
        form.appendChild(inp);
        form.appendChild(btn);
        bar.appendChild(msg);
        bar.appendChild(form);
        bar.appendChild(close);
        document.body.appendChild(bar);
    }
    window.fetch = function(input, init) {
        return nativeFetch(input, init).then(function(resp) {
            if (resp && resp.status === 401 && isSameOriginApi(input)) {
                if (document.body) showUnlockBanner();
                else document.addEventListener('DOMContentLoaded', showUnlockBanner);
            }
            return resp;
        });
    };
})();
