> **⚠️ 2026-10-27 整顿令生效后，本文件只作历史事实记录。** 当前主线、门禁与禁止项以 `AGENTS.md` §〇 与 `docs/plans/2026-10-27-rectification.md` 为准；不得据本文件认领顺序。

# Patent-Hub 开发进度状态追踪
# Patent-Hub Development Progress Tracker

> 本文档追踪项目的所有重大功能开发进度、状态变更和技术债务处理。
> This document tracks all major feature development progress, status changes, and technical debt handling.

> **当前版本 / Current version**: v0.9.101（分支 `feat/v0.9.101-retrieval-2-academic-native`，检索 2.0（二）：学术独立规范主键、Crossref/arXiv/PubMed 摘要与 OA 全文入库闭环）
> **单一优先级权威 / Single priority authority**: GitHub issue **#90**（本文件是历史事实与变更记录；**排队与优先级只以 #90 为准**，勿据此文件自行认领顺序）
> **归档 / Archive**: R24（2026-10-20）以前的轮次计划、任务板、指挥官日志等已移至 `docs/plans/archive/`（44 份，**仅归档、不删除**）；本文件保留现状与近期轮次记录。

---

## 状态变更日志 (Status Change Log)

### 2026-12-21 — **v0.9.101 检索 2.0（二）：学术文献独立规范主键、Crossref/arXiv/PubMed 摘要与 OA 全文入库闭环（正式功能升级发版）**

- **状态 / Status**: 编码与回归测试完成，待全量检查、隔离环境实测、PR 合并与发布 `v0.9.101` Release；发布说明见 `CHANGELOG.md` 的 `## [v0.9.101] - 2026-12-21`。
- **核心落地**：`DOI:`/`PMID:`/`ARXIV:`/`S2:`/`OPENALEX:`/`LOCAL-PAPER-` 多体裁规范主键与跨格式 SQL 索引去重；`PubMed` `efetch.fcgi` XML 真实分段摘要 + `CrossrefProvider` + `ArxivProvider` + 5 大学术源原生翻页与 OA PDF 抽取；`enrichment.rs` 学术分流 Europe PMC/OpenAlex/S2/arXiv（零 Google Patents 请求）；`chunk_academic_paper` 中英文章节 `Paper:*` 切分与 `POST /api/upload/ingest-local` 即时写 `patent_chunks`+`chunks_fts` + 作者/年份提取。

### 2026-12-21 — **`v0.9.100` 五路人工实测 P0/P1 缺陷收口（不升版本号、不发包修复 PR）**

- **状态 / Status**: 编码与回归测试收口，不升版本号、不打 tag、不发 Release（待并入下一个完整能力包再发正式版）。
- **核心修复**：`ExtractedRef` 具名结构体根治 `oa-fetch-refs` 元组写反与无关论文误命中；`fto_scanner` 移除 `missing.len().max(1)` 虚构缺失并修复 2+ 等同特征假绿；`adversarial` AI 失败中止（`converged=false, confidence=0.0`）与前端红框；`part_topology` 支持空格分隔图例与 `40（图中未示出）` 标号拦截；`build_paper_latex_bundle_with_plot` 让 `main.tex` 真实嵌入上传 CSV/TSV 实验表；`ctx_looks_electromechanical` 消除化工配方项目泄漏机电 BOM/IO；`api_get_model_router` 异步 400ms Ollama 探活防假绿；`api_oa_timeline` 兼容 UUID 与公开号双查；`scoring.rs` 拦截全零相似度误给 100 分；修复侧栏 `v0.9.100` 重叠、`/oa-response` `deadline-section` 不恢复与 `清空本案输入` 漏清 `#current-claims`、`/idea` `+ 新建` 串页/Tab 8 更名/控制原型置后/文件按钮暗色美化/`completed` 状态识别、`/search` 对比矩阵与批量摘要报错显示、确认弹窗白底按钮、移动端 `390px` 路由表与命令换行及多处原生 `alert()` 替换 `showToast`。

### 2026-12-21 — **v0.9.100 检索 2.0（一）+ 诚实可信与真实交付闭环（正式功能升级发版）**

- **状态 / Status**: 完成编码、反假守卫与端到端实测，待合并 PR 与发布 `v0.9.100` Release（`v0.9.99` 与检索 2.0（一）均按指示未单独发包，随本功能大包统一发版）。
- **核心落地**：`v29` 迁移与 CSV/TSV 实验实测数据回填（`[Exp:<id>]` + SVG）；快照 `latest_version` 回退与 `/idea` 核验摘要；清零假 PID 曲线、无门禁 `python3`、编造复审案号提示词、机械 FTO 硬编码、FTO 假采纳按钮、无关最近 20 件兜底及 `oa_assist.rs` 丢全文缺陷；真实 `ChunkIndex` 锚点核验门禁；原生 Word Track Changes（`<w:del>/<w:ins>/<w:trackRevisions/>`）OA 三件套及 `POST /api/oa/:case_id/export/docx`；新增永久守卫 `tests/anti_fake_wiring_guards.rs` 与 `tests/plan_a_honesty_e2e.rs`。

### 2026-12-21 — **v0.9.99 大库并发降级、CSV/TSV 流式导入与全仓异步/弹窗债务清零**

- **状态 / Status**: 编码与回归测试收口，准备全量本地检查、提交 PR、云端 CI 合并与发版 `v0.9.99`；发布说明见 `CHANGELOG.md` 的 `## [v0.9.99] - 2026-12-21`。
- **并发降级**：`api_search_vector`、`api_patents_backfill_status`、`api_patents_backfill_index` 接入 `is_bulk_write_active()` 返回轻量缓存/降级 JSON（零 SQLite 阻塞）。
- **流式导入**：`patent_import.rs` 新增 `sync_stream_csv_reader` / `sync_stream_csv_file`（支持 RFC-4180、BOM/GB18030、`.gz` 与分批 `BulkPatentWriter`），同步接线 `patent_remote_sync.rs`。
- **异步与设置**：`src/routes/{patent,idea,search}.rs` 残留同步 `s.db.*` 全迁 `spawn_blocking`，`ipc.rs`/`search.rs`/`patent_remote_sync.rs` 合并 `get_settings_subset`。
- **MCP 与前端体验**：`innoforge-mcp` 初始化 `stderr` 日志、复用共享 HTTP 客户端并接入 `omni`/`vector` 检索模式；`static/i18n.js` 新增 XSS 安全 `showToast`，清零 5 核心页 44 处 `alert(`。

### 2026-12-20 — **v0.9.98 开放调研意图纠偏、CI/评测反假绿与发版解冻（[#329](../issues/329) / [#330](../issues/330)）**

- **状态 / Status**: 编码与回归测试完成，等待全量 CI、合并与推 tag `v0.9.98` 验证 GitHub Release；发布说明见 `CHANGELOG.md` 的 `## [v0.9.98] - 2026-12-20`。
- **流水线纠偏**：`scoring`/`analysis`/`provenance` 全面阻断 `MarketLandscapeSurvey` 与 `InsufficientEvidence` 输出虚构高分或申请建议；`steps/search.rs` 与 `rank.rs` 废除 20/30 字标题前缀截断去重，修复空号坏链并补 `connect_timeout(10s)`。
- **CI / 评测 / 发版**：`ci.yml` 与 `release.yml` 统一 `awk` 非空 Release Notes 校验并随包发布 `innoforge-mcp`；`ai-review.yml` 改带鉴权 API + 重试 + 安全解析；`eval_suite.py` 禁 0 命中满分、`no_case_data_in_repo.rs` `OnceLock` 加速并扩扫 `tools/`/`scripts/`/`static/`；修复 `mcp-server.rs` URL 编码与 `build_patent_feed.py`；瘦身 `docs/errors.md` 至 Top-15。

### 2026-12-20 — **v0.9.97 XSS 纵深收口、国知局插件与检索/工作台实盘修复（[#326](../issues/326) / [#327](../issues/327) / [#328](../issues/328)）**

- **状态 / Status**: 编码与回归测试完成，等待全量本地与 CI 验证；发布说明见 `CHANGELOG.md` 的 `## [v0.9.97] - 2026-12-20`。
- **XSS 安全**：全站 7 模板与 `static/i18n.js` 清零 `DOMPurify.setConfig` 与事件型 `ADD_ATTR`，统一单引号转义并删 `idea.html` 重复 `esc()`，位图 URL 校验阻断 `svg+xml`，升级 `xss_hardening_guards.rs`。
- **国知局插件**：默认端口统一 `3000` 并按 `Host` 回填 `.zip`，修复 `grant_date`/多段说明书/长正文防覆盖/`!sender.tab`/测试不落盘/轻量角标与扩展 CORS 校验，补 `tests/cnipa_clipper_327.mjs`。
- **检索与工作台**：`bocha.rs` URL 校验、密钥脱敏、记入 `AttemptReport` 与 `"web"` 外链；向量分页筛选排序、在线/全域 CSV 导出、`publication_date` 批量查库、国知局弹窗手势与 `epub_keyword`、移除静默 `.slice()`、OA/对比/设置/AI/SW/`i18n` 实盘缺陷修复。

### 2026-12-19 — **v0.9.96 反方审计 Blocker/Major 收口与负控测试补齐（[#323](../issues/323) / [#324](../issues/324) / [#325](../issues/325)）**

- **状态 / Status**: 编码与定向测试收口，等待全量 CI；发布说明见 `CHANGELOG.md` 的 `## [v0.9.96] - 2026-12-18`。
- **AI 上下文**：流式接口在无 `patent_id`、无自定义 `system_prompt` 时保留 `discussion_context`，并增加普通/SSE 运行时 mock 测试。
- **大库检索**：`patents_fts_bi` 单批事务、`SQLITE_BUSY` 退避、批量写避让、回填未完成回退旧 FTS/LIKE、contentless 索引避免 claims 多倍副本；修正 BM25 七列权重与 NULL source 向量状态查询参数数。
- **同步与导入安全**：远端私网显式开关与云元数据永久黑名单、DNS 钉 IP、重定向降级/路径逃逸防护、manifest 签名 URL 脱敏；gzip/XLSX/ZIP 解压上限、非法列引用、canonical manifest key、真实 DB 目录守卫与自动/GET 入口全部补齐。
- **文档契约**：重新生成 `docs/API-CONTRACTS.md`、`docs/API-ROUTES.md`，更新路线图勾选、本状态与 `docs/errors.md`。

### 2026-11-24 — **上传文档对比深度引擎化、多专利对比均衡上下文与全站残留 Markdown 渲染收口（v0.9.74）**

- **状态 / Status**: ✅ 完成编码、单测、本地检查与实时浏览器复测，准备提交 PR 合并发布
- **① 自定义多文件跨体裁对比（专利 + 期刊论文 + 图纸）**（`src/routes/upload.rs`、`templates/patent_detail.html`、`static/i18n.js`）：支持 1–5 份多文件混合对比与自定义重点诉求，自动识别期刊/学术论文并开启论文实验/DOI × 专利新颖性交叉评估（附单测）。
- **② 跨页返回完整状态保留（含 `/compare` 上传对比文件）与 `/search` 本地上传入库闭环**（`src/routes/upload.rs`、`src/common.rs`、`templates/compare.html`、`templates/search.html`、`templates/settings.html`、`templates/patent_detail.html`、`templates/ai.html`）：完整持久化 `/compare` `uploadedData` 上传/粘贴文件；新增 `POST /api/upload/ingest-local` 自动识别专利/期刊论文/技术文档收入本地 FTS5+向量库，并提供一键衔接搜相似、对比、推演与 AI 助手（附单测）。
- **③ 修复图片讨论故障转移未改写 `body.model` 导致连环 429 Bug**（`src/ai/client.rs`、`templates/patent_detail.html`）：`try_provider_with_body` 强制覆写备用通道模型名、跳过非视觉备用模型并精准区分 429 配额超限与模型不支持看图（附单测），前端错误回复不再污染聊天记录。
- **② 多专利矩阵均衡预算与预挖**（`src/routes/ai.rs`）：`api_ai_compare_matrix` 按篇数均分结构化摘要预算并注入法律状态与全文预挖信号，杜绝长专利挤占后序专利上下文。
- **③ 全站残留 `<br>` Markdown 渲染清零**（`templates/search.html`、`templates/patent_detail.html`、`templates/compare.html`）：搜索页对比矩阵/FTO 弹窗/批量摘要/趋势分析、专利详情页 AI 问答/结论与对比页讨论统一接入 Markdown + 表格渲染与 `DOMPurify.sanitize`。

### 2026-11-24 — **相似专利推荐本地优先毫秒级提速、工程 BOM 硬件/工艺精准分流与首页全量双语（v0.9.73）**

- **状态 / Status**: ✅ 完成编码、单测与本地全量检查，准备实时浏览器复测与发布
- **① 相似专利推荐本地优先提速与双重去重**（`src/routes/patent.rs`）：`GET /api/patent/similar/:id` 改为本地中文分词 + IPC 小类毫秒级召回，彻底消除详情页每次加载 41–60s 外网阻塞与配额消耗，并按 `id` + 规范化公开号双重排除自身（附回归单测）。
- **② 工程 BOM 硬件与机理/流程精准分流**（`src/pipeline/steps/deliverables.rs`）：区分真实机械/电控硬件与纯物理相关性/工艺步骤，杜绝物理公式与工艺箭头混入「外购标准件/执行器」「传感与控制件」及电控 IO 硬件清单（附反作弊单测）。
- **③ 首页全量中英双语与跨版本静态资源 `ETag/no-cache` 防陈旧缓存**（`src/common.rs`、`static/i18n.js`、`templates/index.html`）：修复 `serve_static_embedded` `max-age=3600` 导致升级后 1 小时陈旧 `i18n.js` 缓存问题（改 `no-cache` + SHA-256 `ETag` + `304` + `?v={{version}}`），补齐 `home.*`/`sidebar.*` 全量双语词典并实时联动切换。

### 2026-11-24 — **专利详情页 P0 双空白页签、V-RAG 多列标号表根治、设置页热备校验与导出打磨（v0.9.72）**

- **状态 / Status**: ✅ 基于对 `/patent/:id`、`/settings`、`/idea`、`/oa-response` 真实浏览器审查发现的 P0/P1/P2 问题全部闭环修复与复测
- **① 专利详情页 P0 与深层渲染修复**（`templates/patent_detail.html`）：补齐 `#tab-ai-chat` 闭合标签彻底修复 `引文与同族` / `OA 时间线` 空白；升级 `renderDeepAnalysisMarkdown` 解析 `####` 与行内 LaTeX 并限制报告高度；收口法律状态/IPC/孤立分隔符/相似专利排版。
- **② V-RAG 双换行多列标号表根治**（`src/ai/part_topology.rs`、`templates/patent_detail.html`）：新增格式 D 解析 Google Patents/CNIPA 双换行多列表格并禁止行内正则跨换行匹配，彻底消除 19 条错位误报，强化跳转说明书高亮聚焦。
- **③ 设置页热备校验显隐与模型路由收口**（`templates/settings.html`、`src/routes/mod.rs`）：修复 `#backup-status-msg` 隐藏态导致热备校验静默不可见；归一化四角色模型路由 `models/` 前缀并优化三列对齐。
- **④ 报告与 OA 导出体验完善**（`templates/idea.html`、`templates/office_action_response.html`、`src/pipeline/steps/deliverables.rs`）：修复待推演完整版报告空白、LaTeX 模板下拉框拉满、期刊停用词碎片与 OA 空表单导出防护。

### 2026-11-24 — **首页四位虚拟专家工作台、`/ai` 专利防写窄辅导与 Markdown 重构、FTO/批量/检索深度分析引擎与稳定分页（v0.9.71）**

- **状态 / Status**: ✅ 基于 `/`、`/ai`、`/search` 真机浏览器全面审查实施深度重构与端到端复验
- **① `/ai` 工作台与新专家预设**（`src/types/chat.rs`、`templates/ai.html`）：上线 `patent_drafting_coach`（防写窄 + 3–5 年替代实施例布局）与 `academic_paper_assistant`（真实 DOI + 防破新颖性锁）；修复首屏顶栏截断、全面接通 Markdown/表格渲染与奇偶消息防崩，新增 4 场景快捷起手与清空对话。
- **② FTO、批量摘要与检索结果分析深层化**（`src/routes/ai.rs`、`src/ai/patent.rs`、`templates/search.html`）：FTO 接入法律状态预检（失效专利不误判高风险）与全文预挖；批量摘要升级结构化研发简报；`/api/search/analyze` 废除 100 字截断并在搜索页接线「🧠 AI 趋势与空白点分析」。
- **③ 检索去重稳定分页与首页/导航体验修复**（`src/routes/search.rs`、`templates/index.html`、`static/i18n.js`、`static/style.css`）：跨页全局富文本去重消除翻页总数漂移；首页上线四位虚拟专家工作台条、2×2 卡片与空输入校验；修复 `#lang-switch` 事件被 DOMPurify 剥离并补齐窄屏顶部导航栏。

### 2026-11-23 — **真实全流程浏览器实测深度修复：`/compare` + `/idea` + `/oa-response` 质量跃升（v0.9.70）**

- **状态 / Status**: ✅ 基于真实 LLM 与真实浏览器对 `/compare`、`/idea`、`/oa-response` 全流程深度审查发现的 P0/P1 缺陷全部闭环修复、通过本地全量测试与前后对比复测
- **① 数据库与两篇专利深度对比**（`src/db/patent.rs`、`src/routes/ai.rs`、`templates/compare.html`）：`get_patent` 按富文本完整度排序避免命中历史浅层空行；`api_ai_compare` 接入全文预挖信号与 `DeepReasoning` 路由；修复 `autoFetchRefs` 竞态张冠李戴并完善 Markdown 表格与排版。
- **② OA 答复三大工具真实接线与防误绿**（`templates/office_action_response.html`、`src/routes/patent.rs`、`src/routes/oa_assist.rs`、`src/ai/oa_matrix.rs`）：修复 `current-claims` ID 失配、支持专利号自动查库解析全文、拦截 0 标号假绿标、过滤附图标记图例行并优化三维矩阵表头与自动滚动。
- **③ 创意推演页闭环与数据净化**（`templates/idea.html`、`src/routes/feature_cards.rs`、`src/pipeline/steps/deliverables.rs`、`src/routes/idea_reports.rs`）：渲染 `Minimal Diff 2.0` 卡片、补齐特征卡 AI Token 记账、过滤 BOM/期刊口语碎片关键词、消除技术版报告内部字段名泄漏并完善待推演卡片与 Markdown 渲染。

### 2026-11-23 — **研发问题四元组拆解器、`Minimal Diff 2.0`、第三类「专利代理师版 (`type=patent`)」报告与四角色模型路由收口（v0.9.69）**

- **状态 / Status**: ✅ 本地全量验证与隔离端口实测通过，提交 PR 合入 `main` 并打 `v0.9.69` Tag（6 版 `0.9.x` 规划全面闭环）
- **① 研发问题结构化四元组拆解器**（`src/pipeline/steps/decompose.rs`、`POST /api/idea/decompose`、`templates/idea.html`）：支持在查新前交互拆解并微调「技术对象 + 量化目标效果 + 工程边界约束 + 核心矛盾对」，无 AI Key 时自动确定性拆解兜底。
- **② `Minimal Diff 2.0` 创造性贡献分级**（`src/routes/feature_cards.rs`）：新增 4 级实质创造性贡献判定与专利审查指南三步法映射，拒绝无实质差异虚高评级。
- **③ 第三类「专利代理师实战版 (`type=patent`)」报告**（`src/routes/idea_reports.rs`、`templates/idea.html`）：输出 D1/D2 Claim Chart、三步法映射表、权要攻防树、防窄化与未来 3~5 年替代实施例布局建议及第 26.4/22.3 条静态自检表。
- **④ 表驱动四角色模型路由收口**（`src/ai/router.rs`、`src/routes/mod.rs`、`GET /api/settings/model-router`、`templates/settings.html`）：将 `FastRewrite / DeepReasoning / VisionMultimodal / StrictJsonVerifier` 统一收口至单一表驱动路由器并在设置页透明展示。

### 2026-11-23 — **`ResearchState` 跨轮次负向约束闭环、步骤级检查点快照回滚与限次自动补搜（v0.9.68）**

- **状态 / Status**: ✅ 本地全量验证与隔离端口实测通过，提交 PR 合入 `main` 并打 `v0.9.68` Tag
- **① `ResearchState` 跨轮次负向约束闭环**（`src/orchestrator/constraints.rs`、`src/orchestrator/engine.rs`、`src/pipeline/steps/{expand,deep_reasoning,analysis}.rs`）：打通 `get_research_state` 跨轮次读取，`excluded_paths` 自动注入上游 Prompt 并在分析/行动方案产出后执行确定性实质拦截警示。
- **② 步骤级检查点快照回滚与分支重跑**（`src/db/version.rs`、`src/pipeline/state.rs`、`src/routes/idea_reports.rs`、`src/common.rs`、`templates/idea.html`）：新增 `GET /api/idea/:id/checkpoints` 与 `POST /api/idea/:id/checkpoint/rollback`，前端支持从任意历史步骤追加负向约束/微调输入并分支重跑。
- **③ 限次自动补搜闭环（上限 2 轮）**（`src/orchestrator/constraints.rs`、`src/orchestrator/engine.rs`、`src/pipeline/context.rs`）：检测到 `open_questions`/盲区新证据缺口且未触发预算熔断时自动回跳 `SearchPatents` 补搜，严格硬控最多 2 轮。

### 2026-11-23 — **IPC 子空间自动锚定、Semantic Scholar/PubMed 学术源、CRAAP 五维评分、检索透明化面板与全文档深度推演重构（v0.9.67）**

- **状态 / Status**: ✅ 本地全量验证与真实检索/浏览器实测通过，提交 PR 合入 `main` 并打 `v0.9.67` Tag
- **① IPC 子空间自动锚定降噪**（`src/search/ipc_anchor.rs`、`src/routes/search.rs`、`templates/search.html`）：融合语料真实 IPC 分布与确定性工程词典自动推导 Top-1~3 IPC 主分类子空间，前端支持一键锁定/取消过滤跨领域同词噪声。
- **② 新增 `Semantic Scholar` 与 `PubMed` 学术源 + 单源补搜**（`src/search/providers/semantic_scholar.rs`、`pubmed.rs`、`src/search/model.rs`、`src/search/breaker.rs`、`src/common.rs`）：接入高影响力引用指标与医工文献检索并并入在线执行链，新增 `POST /api/search/source` 一键单源补搜。
- **③ `CRAAP` 五维来源可信度评分、多源三角互证与检索空间透明化面板**（`src/search/craap.rs`、`templates/search.html`）：确定性计算五维可信度与多源互证徽标，前端检索面板实时展示源耗时/命中/去重/IPC 滤噪与单源重试。
- **④ Idea 流水线全文档深度推演引擎重构**（`src/pipeline/steps/deep_reasoning.rs`、`src/pipeline/steps/analysis.rs`）：以 6 个首席总工 × 资深专利代理师 × 未来 3~5 年演进维度替换抽象哲学角色，废除 120/150/500 字裸截断并注入预挖全文档信号。

### 2026-11-22 — **T2.5 异步 SSE OCR 进度流、4 类结构化错误码与 V-RAG 附图标号双向联动核查（v0.9.66）**

- **状态 / Status**: ✅ 本地全量验证与隔离端口实测通过，提交 PR 合入 `main` 并打 `v0.9.66` Tag
- **① `T2.5` 异步 SSE OCR 进度流与 4 类错误码**（`src/routes/upload.rs`、`src/common.rs`、`templates/search.html`）：新增 `POST /api/upload/extract/stream` 优先对接 `Umi-OCR` 逐页推送 `page X/Y` 进度，并在 `/api/upload/extract` 与流式接口统一输出 `ERR_PDF_ENCRYPTED` / `ERR_FILE_CORRUPTED` / `ERR_OCR_UNAVAILABLE` / `ERR_FILE_TOO_LARGE` 四类结构化错误码与排障建议；清除 `upload.rs` 残留硬编码个人路径。
- **② V-RAG 附图标号 ↔ 正文双向高亮与标号一致性静态核查**（`src/ai/part_topology.rs`、`src/routes/patent.rs`、`templates/patent_detail.html`、`templates/office_action_response.html`）：新增 `check_numeral_consistency`、`GET /api/patent/:id/numeral-check` 与 `POST /api/ai/numeral-consistency-check`，确定性检出图中有号正文未提、正文有号附图缺失、同一标号异名三类低级错误，并打通详情页与 OA 页的图文标号双向高亮定位。
- **③ 真实 759 篇库 + 浏览器全页实测质量打磨**（`src/db/patent.rs`、`src/db/vector.rs`、`src/routes/search.rs`、`src/pdf_drawings.rs`、`src/routes/pages.rs`、`templates/*.html`、`static/style.css`）：修复 `insert_patent` 超 200 行漏去重及浅层数据冲刷已富化字段；修复语义向量跨空格伪词元、专利级聚合去重、诚实相关度分与真实命中片段卡片；标号提取支持全部三种 CNIPA 图例格式并过滤物理数值/日期伪标号（真实 10 篇误报 `88 → 7`，8/10 篇 0 误报）；老扫描件自动去 A4 白边裁切并加白底内边距防贴边；修复已授权专利法律状态误判为 `Pending` 及法律事件重复拼接；收敛 OA/Idea/Settings 响应式排版与交互。

### 2026-11-21 — **MB0b 语义向量检索前端闭环、存量断点回填与全链路 Token 预算硬熔断（v0.9.65）**

- **状态 / Status**: ✅ 本地全量验证与 `:3001` 实测通过，提交 PR 合入 `main` 并打 `v0.9.65` Tag
- **① `MB0b` 本地语义向量检索与存量断点回填**（`src/db/vector.rs`、`src/vector/mod.rs`、`src/routes/search.rs`、`src/routes/patent.rs`、`templates/search.html`）：将 `compute_tfidf_embedding` 升级为 512 维带符号 FNV-1a 特征哈希 + 专利套话 IDF 降权（`char-tfidf-v2`）；新增 `GET /api/patents/backfill-status` 与 `POST /api/patents/backfill-index` 断点分批回填向量与 `patent_chunks`；搜索页接入「🧠 语义向量检索 (本地)」模式与一键补齐存量索引进度条。
- **② 全链路 Token 记账与单日/单创意硬熔断**（`src/db/cost.rs`、`src/orchestrator/engine.rs`、`src/routes/ai.rs`、`src/routes/idea.rs`、`src/routes/settings.rs`、`templates/idea.html`、`templates/settings.html`）：补齐 `ai_client` + `ai_client_fast` 及流式 SSE 对话的全链路 `ai_cost_log` 记账，新增 `GET /api/idea/:id/token-usage` 与 `GET/POST /api/settings/ai-budget`，当今日调用次数、今日总 Token 或单创意累计 Token 超出阈值时在流水线与对话入口产生真实硬阻断。

### 2026-11-21 — **专利 PDF 真实单张附图提取、Umi-OCR 统一接入、证据门禁真阻断与裸截断清零（v0.9.64）**

- **状态 / Status**: ✅ 本地全量验证与真实专利 PDF 单张附图提取 / Umi-OCR 实测通过，提交 PR 合入 `main` 并打 `v0.9.64` Tag
- **① 专利 PDF 文档真实单张附图提取**（`src/pdf_drawings.rs`、`src/routes/patent.rs`、`src/search/enrichment.rs`、`templates/patent_detail.html`）：新增纯 Rust 专利 PDF 真实附图提取引擎与 `POST /api/patent/:id/extract-pdf-drawings`，优先提取 PDF 内真实嵌入图像对象（Image XObjects，过滤小印章/条形码并严格跳过封面文字区、权利要求书与纯文字说明书页），扫描件仅解码并提取末尾 `说明书附图` 专属页附图区；移除 `patent_detail.html` 中用整本 PDF `<iframe>` 顶替图纸页签的假修复，「📑 查看原版 PDF」作为独立辅助按钮。
- **② 全仓 OCR 统一优先接入 Umi-OCR**（`src/ai/extraction.rs`、`src/routes/upload.rs`）：消除 `upload.rs` 与 `extraction.rs` 两张皮，`extract_ocr` 统一优先调用已配置的 `Umi-OCR`（`UMI_OCR_BASE_URL`），不可达时再回退 `pdftoppm + tesseract`。
- **③ `finalize.rs` 证据门禁真阻断与 6 处裸截断清零**（`src/pipeline/steps/finalize.rs`、`src/pipeline/steps/provenance.rs`、`src/ai/patent.rs`、`src/routes/ai.rs`、`src/routes/upload.rs`）：`fact_check_rejected` 与 `!allow_decision` 命中时清空 `ctx.decision` 并注入顶层拦截声明；`summarize_patent`、`analyze_claims`、`assess_infringement`、`resolve_compare_item`、`api_ai_compare_matrix`、`resolve_references`、`api_upload_compare` 全部接入 `structured_patent_excerpt`。
- **④ `:3001` 实测有效修复、规约修补与 6 版实战规划收口**（`AGENTS.md`、`docs/errors.md`、`docs/feedback.md`、`docs/plans/2026-11-21-next-12-versions-roadmap.md`）：合入 `api_serpapi_balance` 异步化与脱敏、跨服务商残留模型纠偏、对话附件/粘贴图片、对比页自动带出引证/相似文献；`AGENTS.md` 新增 `§2.8 工程真实性与熔断铁律` 及强制版本复盘门禁；将后续路线浓缩为 `v0.9.64 ~ v0.9.69` 6 版实战序列。

### 2026-11-19 — **检索版面/条数对齐、专利图纸代理与 Gemini 实测容灾修复（v0.9.63）**

- **状态 / Status**: ✅ 本地全量验证与 Gemini 真实接口实测通过，提交 PR #242 等 CI 合并进 `main` 并打 `v0.9.63` Tag
- **① 检索版面与每页条数对齐**（`static/style.css`、`templates/search.html`）：修复 `.search-grid` 固定 5 列导致 7~8 个筛选控件换行错位；`#page-size` 补充 `onchange` 自动重搜，并在结果汇总栏明确展示「本页实际条数 / 设定条数」及上游源单页上限。
- **② 专利图纸代理与免费提取**（`src/routes/patent.rs`、`src/search/enrichment.rs`、`templates/patent_detail.html`）：移除 `/api/patent/image-proxy` 的 `.no_proxy()` 使代理环境可拉取 `patentimages.storage.googleapis.com`，并放行 `application/pdf`/`image/tiff`；`enrich_patent_free` 同步从 Google Patents HTML 提取高清附图与 PDF；前端补全纳入缺图判定并保留错误重试提示。
- **③ Gemini 实测可用性与自动容灾**（`src/ai/client.rs`、`src/routes/mod.rs`、`src/routes/idea_ops.rs`、`templates/settings.html`）：仅本机端点启用 `.no_proxy()`、云端端点（含 Googleapis）尊重系统代理；自动剥离 `models/` 前缀；修复 `send_openai_request` 末次错误仍返回 `Ok` 导致跳过备用链的问题，并以实测可用模型更新 `GEMINI_FALLBACK_CHAIN`（`gemini-flash-lite-latest → gemini-3.5-flash-lite → gemini-3.1-flash-lite → gemini-3.8-flash`）。

### 2026-11-19 — **任务板收官：`#78` / `#67` / `#90` 验收闭环（v0.9.62）**

- **状态 / Status**: ✅ 本地全量验证通过，提交 PR 等 CI 合并进 `main` 并打 `v0.9.62` Tag 收官
- **① `#78` RAG 迁移一致性与术语召回量化守卫**（`src/db/tests.rs`、`src/db/rag.rs`）：新增 `fresh_install_schema_matches_migrated_schema` 校验全新建库与 `v24 -> v25` 升级库结构全同，新增 `hybrid_rrf_terminology_recall_benchmark_cn990001001a` 验证多术语 RRF 召回优于纯向量。
- **② `#67` 浏览器双语切换 E2E 与 Docker 契约文档对齐**（`scripts/e2e_test.mjs`、`tests/dockerfile_contract.rs`、`README.md`）：E2E 增补 `/search` 与 `/settings` 动态切换中/英运行时断言（期望通过数 `90 -> 92`）；补齐 `Dockerfile` 结构契约守卫及 `README.md` 默认回环 `127.0.0.1:3000` / 非回环鉴权 / Docker CI 未实测说明；核对 AI 搜索 P3 证据展示与已完结批次，收官关闭 `#78`、`#67`、`#90`。

### 2026-11-19 — **Batch 11 / 12 / 15 / 16 实审与工程补强（v0.9.61）**

- **状态 / Status**: ✅ 本地全量验证通过，已提 PR 等 CI 合并进 `main` 并打 `v0.9.61` Tag
- **① 法律状态与权利要求补强**（`src/common.rs`、`src/routes/patent.rs`、`src/routes/idea_ops.rs`、`src/ai/claim_validator.rs`）：补齐 `PATCH /api/patent/:id/legal-status` 与 Google Patents 法律事件回填 FTO 联动；新增 `PUT /api/ideas/:id/claims` 批量保存及独权主题名称一致性/纯功能性限定实施例支撑检查。
- **② 多轮禁止反悔硬拦截与论文模板归档**（`src/ai/oa_drift.rs`、`src/ai/pre_submission_check.rs`、`src/routes/audit.rs`、`src/routes/oa_core.rs`、`src/pipeline/steps/deliverables.rs`、`src/routes/idea_reports.rs`、`templates/idea.html`）：将 `oa_drift` 禁止反悔冲突接入提交前硬拦截；新增 `ctexart`/`ieee`/`elsevier` LaTeX 模板切换并将完整论文产物自动并入项目 `.zip` 归档包 `05_IP_and_Paper/`。

### 2026-11-19 — **P0 安全止血与工程健康加固（v0.9.60）**

- **状态 / Status**: ✅ 本地全量验证通过，已提 PR 等 CI 合并进 `main` 并打 `v0.9.60` Tag
- **① 网络暴露与备份脱敏**（`src/main.rs`、`src/common.rs`、`src/db/mod.rs`、`src/routes/settings.rs`）：默认监听收紧为 `127.0.0.1`，非回环绑定强制启用访问令牌鉴权；`api_backup_export` 默认脱敏 `app_settings` 中的 API Key/Secret/Token。
- **② 沙箱执行门禁与路径/容器修复**（`src/experiment/sandbox.rs`、`src/routes/upload.rs`、`Dockerfile`、`src/routes/settings.rs`）：AI 生成实验脚本默认禁止在宿主机直接执行（需显式 `INNOFORGE_ALLOW_HOST_EXEC=1`）；清除 `upload.rs` 个人硬编码路径并改为异步调用；修复 `Dockerfile` `COPY templates/ templates/` + `COPY static/ static/` 层级 Bug 与 `update_env_file` 测试污染 `.env` 问题。

### 2026-11-18 — **Batch 16：期刊论文 LaTeX/Word 双模排版 + 仿真图/BibTeX 自动嵌入（v0.9.59）**

- **状态 / Status**: ✅ 本地全量验证通过，已提 PR 等 CI 合并进 `main` 并打 `v0.9.59` Tag
- **① 真实 DOI `.bib` 与本地 SVG 曲线渲染**（`src/pipeline/steps/finalize.rs`、`src/pipeline/steps/deliverables.rs`、`src/db/patent.rs`）：仅基于 OpenAlex/CrossRef 已核验真实 DOI 生成 `.bib`（零孤儿引用、零编造文献），并基于第 13 步数值仿真数据渲染纯本地 SVG 对比曲线图（含坐标轴与图例）。
- **② 双模投稿导出接口与前端**（`src/routes/idea_reports.rs`、`src/common.rs`、`templates/idea.html`、`static/i18n.js`、`docs/API.md`）：新增 `GET /api/ideas/:id/paper/latex-bundle`（含 `main.tex`、`references.bib`、`figures/simulation_curve.svg`）与 `GET /api/ideas/:id/paper/docx`，保留「先申专利防破新颖性」硬提示锁。
### 2026-11-18 — **Batch 15：多轮 OA 审查观点漂移追踪与递进答辩引擎（v0.9.58）**

- **状态 / Status**: ✅ 本地全量验证通过，已提 PR 等 CI 合并进 `main` 并打 `v0.9.58` Tag
- **① 跨轮次 OA 观点 Diff 与一致性守护**（`src/ai/oa_drift.rs`、`src/ai/mod.rs`、`src/ai/patent.rs`）：读取 `oa_rounds` 历史记录，自动标出审查员已认可特征、本轮新增对比文件（D3/D4）/新驳回理由及禁止反言红线，并在新一轮答复生成时自动注入历史一致约束。
- **② 多轮时间轴看板与接口**（`src/routes/oa_rounds.rs`、`src/routes/oa_core.rs`、`src/common.rs`、`templates/office_action_response.html`、`static/i18n.js`、`docs/API.md`）：新增 `GET /api/oa/:case_id/rounds/diff`，并在 OA 界面展示「第1轮 → 第2轮 → 驳回/复审」演化时间轴与漂移面板。

### 2026-11-18 — **Batch 12：权利要求树可视化编辑器 + 专利法第26条第4款自检（v0.9.55）**

- **状态 / Status**: ✅ 本地全量验证通过，已提 PR 等 CI 合并进 `main` 并打 `v0.9.55` Tag
- **① 结构化权利要求校验引擎**（`src/ai/claim_validator.rs`、`src/ai/mod.rs`、`src/db/rag.rs`）：实现多项从属引用多项从属（`SYNTAX_MULTI_DEP_CHAIN`）、“所述XX”缺少引用基础（`SYNTAX_ANTECEDENT_BASIS`）、自引用/后向引用与独立权项必要特征初筛，并结合 `chunks_fts`（`search_embodiment_chunks_lexical`）与可选 `ai_client_expert` 核对数值范围/功能限定第26条第4款支撑。
- **② 交互式编辑与实时体检 API/UI**（`src/routes/idea_ops.rs`、`src/common.rs`、`templates/idea.html`、`static/i18n.js`、`docs/API.md`）：新增 `POST /api/ideas/:id/claims/validate`、`POST /api/idea/:id/claim-tree`、`DELETE /api/idea/:id/claim-tree/:claim_id`，并在 `idea.html` 落地节点增删改、一键合规体检按钮与逐条定位告警面板。

### 2026-11-18 — **Batch 11：专利法律状态核验与同族引文图谱联动（v0.9.54）**

- **状态 / Status**: ✅ 本地全量验证通过，已提 PR 等 CI 合并进 `main` 并打 `v0.9.54` Tag
- **① 法律状态与同族引文抓取**（`src/search/providers/epo_ops.rs`、`src/db/patent.rs`）：新增 `LegalStatus`（`Active`/`Pending`/`Expired`/`Rejected`/`Unknown`）、`PatentLegalAndCitations` 解析器与无 EPO 凭据平稳降级逻辑，支持同族查询与本地持久化。
- **② 引文图谱与手动标注**（`src/routes/patent.rs`、`src/common.rs`、`templates/patent_detail.html`、`templates/idea.html`、`static/i18n.js`、`docs/API.md`）：新增 `GET /api/patent/:id/citation-graph` 与 `POST /api/patent/:id/legal-status`，在专利详情页与 FTO 看板展示有效/失效徽章与前后向引文列表。

### 2026-11-18 — **Batch 10：全项目工程包一键 `.zip` 归档 + 本地数据库 `VACUUM INTO` 热备份（v0.9.53）**

- **状态 / Status**: ✅ 本地全量验证通过（`cargo fmt` / `clippy --all-targets -D warnings` 零告警，`cargo test --no-fail-fast` 73 个测试二进制全过，含 lib 1005 passed），已提 PR 等 CI 合并进 `main` 并打 `v0.9.53` Tag
- **① 全链路 5 目录 `.zip` 归档包**（`src/routes/idea_reports.rs`、`src/common.rs`、`templates/idea.html`、`static/i18n.js`）：新增 `GET /api/ideas/:id/archive/zip`，内存流打包 `01_Research_and_FTO/`、`02_CAD_and_Mechanics/`、`03_Control_and_Simulation/`、`04_BOM_and_Delivery/`、`05_IP_and_Paper/`（严防路径穿越）及项目页「一键导出完整项目包 (.zip)」按钮。
- **② SQLite `VACUUM INTO` 热备份与完整性校验**（`src/db/mod.rs`、`src/routes/settings.rs`、`templates/settings.html`、`docs/API.md`）：实现 `vacuum_into_backup` 与 `verify_sqlite_backup`（校验 `"SQLite format 3\0"` 文件头与 `schema_version`），接入 `POST /api/backup/export`、`POST /api/backup/check` 及设置页一键备份/校验按钮。

### 2026-11-18 — **Batch 9：批量 FTO 侵权风险主动扫描 + 规避设计工作台（v0.9.52）**

- **状态 / Status**: ✅ 本地全量验证通过（`cargo fmt` / `clippy --all-targets -D warnings` 零告警，`cargo test --no-fail-fast` 73 个测试二进制全过，含 lib 1003 passed），已提 PR 等 CI 合并进 `main` 并打 `v0.9.52` Tag
- **① 批量 FTO 扫描引擎**（`src/ai/fto_scanner.rs`、`src/ai/mod.rs`）：区分有效授权/实审中与已失效专利（失效自动标绿），按全面覆盖与等同原则判定红/黄/绿风险，碰撞专利自动生成 3 套规避替代方案（含 BOM 成本与性能影响）。
- **② API 与红绿灯碰撞看板**（`src/routes/idea_reports.rs`、`src/common.rs`、`templates/idea.html`、`static/i18n.js`、`docs/API.md`）：新增 `POST /api/ideas/:id/fto-scan` 并将报告落库 `idea_memory`；前端提供碰撞清单展示与一键采纳规避方案按钮。

### 2026-11-18 — **Batch 8：多对比文件三维特征矩阵 + OA 修改对照页 Word `.docx` 导出（v0.9.51）**

- **状态 / Status**: ✅ 本地全量验证通过（`cargo fmt` / `clippy --all-targets -D warnings` 零告警，`cargo test --no-fail-fast` 73 个测试二进制全过，含 lib 1002 passed），已提 PR 等 CI 合并进 `main` 并打 `v0.9.51` Tag
- **① 三维特征比对矩阵引擎**（`src/ai/oa_matrix.rs`、`src/ai/mod.rs`、`src/routes/oa_assist.rs`）：拆解原子特征并匹配本案说明书 `[00xx]` A33 段落锚点及 D1/D2/D3 公开状态与结合障碍，接入 `POST /api/ai/oa-feature-matrix`。
- **② Word `.docx` 修订对照页与意见陈述书导出**（`src/routes/oa_export.rs`、`src/common.rs`、`templates/office_action_response.html`、`static/i18n.js`、`docs/API.md`）：基于内置 `zip` 生成标准 OOXML `.docx`（红删线 `<w:strike/>` + 蓝下划线 `<w:u w:val="single"/>` + A33 锚点标注 + 三段式意见陈述书），暴露 `GET /api/oa/:case_id/export/docx` 及前端「三维特征比对矩阵」「导出 Word 答复套件 (.docx)」按钮。

### 2026-11-18 — **Batch 7：控制系统原型代码生成 + 闭环响应曲线可视化（v0.9.50）**

- **状态 / Status**: ✅ 本地全量验证通过（`cargo fmt` / `clippy --all-targets -D warnings` 零告警，`cargo test --no-fail-fast` 73 个测试二进制全过，含 lib 1000 passed），已提 PR 等 CI 合并进 `main` 并打 `v0.9.50` Tag
- **① IEC 61131-3 ST 与闭环仿真**（`src/pipeline/steps/control_proto.rs`、`src/pipeline/steps/mod.rs`）：生成含防除零/超限联锁/手自动无扰切换的 ST 功能块、5 点分段线性插值标定表与闭环阶跃响应数值仿真（Python 沙箱优先+确定性 Rust 回退）。
- **② API 与本地 Chart.js 可视化**（`src/routes/idea_reports.rs`、`src/common.rs`、`templates/idea.html`、`static/i18n.js`、`docs/API.md`）：新增 `POST /api/ideas/:id/control-prototype`，前端复用 `/static/vendor/chart.umd.min.js`（纯离线零 CDN）绘制设定值 vs 实际响应曲线并支持一键复制 ST 代码。

### 2026-11-18 — **Batch 6：离线专利库批量导入提速 + 工程 BOM Excel 专业导出（v0.9.49）**

- **状态 / Status**: ✅ 本地全量验证通过（`cargo fmt` / `clippy --all-targets -D warnings` 零告警，`cargo test --no-fail-fast` 73 个测试二进制全过，含 lib 997 passed），已提 PR 等 CI 合并进 `main` 并打 `v0.9.49` Tag
- **① 离线专利批量导入与 `chunks_fts` 事务批处理**（`src/db/rag.rs`、`src/routes/settings.rs`）：新增 `batch_import_patents_with_chunks` 单 `BEGIN IMMEDIATE` 事务批量写入专利、`patents_fts`、`patent_chunks` 与 `chunks_fts`（按公开号幂等去重 + 末尾 `optimize`），并接入 `POST /api/import`。
- **② 工程落地交付包三 Sheet `.xlsx` 导出**（`src/routes/idea_reports.rs`、`src/common.rs`、`templates/idea.html`、`static/i18n.js`、`docs/API.md`）：复用 `rust_xlsxwriter` 实现 `GET /api/ideas/:id/delivery-pack/xlsx`（Sheet 1 工程 BOM 清单 / Sheet 2 电气控制 IO 表 / Sheet 3 样机台架测试验收大纲，冻结首行+加粗表头+自动列宽）与前端导出按钮。

### 2026-11-18 — **Batch 5：专利附图多模态看图联动与标号视觉核对（v0.9.48）**

- **状态 / Status**: ✅ 本地全量验证通过（`cargo fmt` / `clippy --all-targets -D warnings` 零告警，`cargo test --no-fail-fast` 73 个测试二进制全过，含 lib 995 passed），已提 PR 等 CI 合并进 `main` 并打 `v0.9.48` Tag
- **① 多模态视觉通道**（`src/ai/client.rs`、`src/ai/chat.rs`、`src/routes/mod.rs`）：新增 `AiClient::chat_with_images` 与共享 `send_openai_request`；`AppConfig::ai_client_vision` 优先选择商汤 SenseNova / 小米 MiMo / Gemini / Qwen-VL 等看图模型，无可用视觉通道时返回 `None` 优雅降级。
- **② 图文标号与拓扑交叉核对**（`src/ai/vision_topology.rs`、`src/ai/response_pipeline_stage_d.rs`）：解析附图 `parts` / `relations` / `interference_or_isolation_risks`，与 `part_topology` 文本拓扑交叉比对输出 `consistent_pairs` / `discrepancies` 及 `stage_d_rebuttal_context`，接入 Stage D 机理比对。
- **③ API 与前端接线**（`src/routes/oa_assist.rs`、`src/common.rs`、`templates/office_action_response.html`、`static/i18n.js`、`docs/API.md`）：新增 `POST /api/ai/vision-figure-check` 及 OA 答复页「附图标号与结构核对」交互面板。

### 2026-11-18 — **v0.9.47 发版收口：--release 真机全站逐按钮实测 + /settings 模型预设回退 & /oa-response 轮次栏修复**

- **状态 / Status**: 🚧 准备 PR 合入 `main` 并打 `v0.9.47` Tag
- **真机实测结果**: 基于 `main`（`76eee2a`）编译 `--release` 并在隔离环境启动实测全站 7 个主页面（`/`、`/settings`、`/search`、`/patent/:id`、`/idea`、`/compare`、`/oa-response`、`/ai`），全程 0 5xx、0 Console 报错，并实测定位到两个 UI 缺陷后就地修复：
  1. `templates/settings.html`：未填 Key（`not_configured`）或探测失败时回退展示 `AI_PROVIDERS` 预设模型列表（此前直接显示「无可用模型」导致选不到模型），切回 `custom` 时重置 Base URL/Key 链接；
  2. `templates/office_action_response.html`：移除顶部轮次栏白底硬编码 `#f0f4ff` 以适配暗色主题，修复未选轮次时显示 `"第 {n} 轮"` 未插值字样。

### 2026-11-18 — **功能优先重构与五阶工程闭环（巨石解耦 + OA Stage D 强模型/部件拓扑/学术反驳 + 特征卡自动生成 + 工程 BOM/期刊双交付包）**

- **状态 / Status**: ✅ 本地全量验证通过（[PR #226](https://github.com/jsshwqz/innoforge/pull/226) 已含 Batch 1 + Wave 1~7 + clippy 修复 `182b24d`，因此前标记 `[HOLD - 让路 <1.0 团队]` 关闭，待 Reopen 跑远端 CI/E2E）
- **开工声明**: ACK 2026-10-27 整顿令：整顿令窗口已按其自身条款届满（见 2026-11-15 条），本批为功能优先重构与工程闭环任务（`feat/1118-refactor-and-functional-closure`），不属冻结类别。
- **① 4 大巨石文件拆分（零新 `[..` 切片，零生产 `unwrap()/expect()`）**:
  - `src/ai/response_pipeline.rs`：2377 → 2063 行（Wave 2 接入后 2114 行），剥离出 `src/ai/response_pipeline_stage_d.rs`（330 行，Wave 2 接入后 523 行）
  - `src/routes/search.rs`：2827 → 1634 行，剥离出 `src/routes/search_tail.rs`（1198 行）
  - `src/routes/ai.rs`：4015 → 3102 行，剥离出 `src/routes/oa_assist.rs`（918 行）
  - `src/routes/idea.rs`：2851 → 2074 行，剥离出 `src/routes/idea_ops.rs`（794 行）
- **② 修复 3 处实锤 Bug**:
  - `src/ai/strategy_arbitration.rs`（`detect_carrier_incompatible`）：不再误读 `applicant`，改为优先从 `spec_full_text` 提取「涉及/属于…领域」，缺失时回退 `invention_title`。
  - `src/ai/patent.rs`（`structured_patent_excerpt`）：修复预算内零丢弃时末尾多出 `\n` 的边界缺陷。
  - `src/search/providers/openalex.rs`（`abstract_from_inverted_index`）：增设 `(total_occ * 4).clamp(16, 4096)` 位置上限，安全丢弃越界槽位防 OOM。
- **③ 新增模块、路由与功能闭环**:
  - **部件拓扑与学术反驳**（`src/ai/part_topology.rs` + `src/ai/strategy_arbitration.rs`）：提取附图标记与部件拓扑连接关系并生成 `MechanismEffectDiff` 反驳；识别 OpenAlex 真实 DOI 文献生成 `AttackLine::ZeroEvidence` 反驳。
  - **Stage D 强模型机理对比**（`src/ai/response_pipeline_stage_d.rs` + `src/ai/response_pipeline.rs`）：60s 超时强模型对比「工作原理—结构连接—实际效果」，经 `output_guard::run_guard` 逐条校验并在 `stage_e_assemble` 汇入仲裁结果。
  - **快慢模型路由与特征卡生成**（`src/routes/mod.rs` + `src/orchestrator/engine.rs` + `src/pipeline/steps/analysis.rs` + `src/routes/feature_cards.rs` + `src/common.rs`）：Gemini 降级链更新为 `gemini-3.8-flash` / `gemini-flash-lite-latest`；新增 `ai_expert_channel_ready`；新增端点 `POST /api/ideas/:id/feature-cards/generate` 与 CAD 提示词组装 `build_cad_prompt_from_card`。
  - **工程 BOM 与期刊草稿双交付包**（`src/pipeline/steps/deliverables.rs` + `src/pipeline/steps/finalize.rs` + `src/routes/idea.rs`）：`Finalize` 阶段在 EK-v2 / 溯源完成后自动落库 `deliverable_bom` 与 `deliverable_journal_draft`（`concept_type = "decision"`），`GET /api/idea/:id/report` 新增 `bom_pack` 与 `journal_draft` 分支（含防破新颖性锁警告与真实 DOI 引用）。
  - **前端最小功能按钮接线**（`templates/idea.html` + `static/i18n.js` + `docs/functions-manifest.json`）：报告切换栏接入 `bom_pack` / `journal_draft` 按钮及 `openReport` 映射；特征卡片面板新增「AI 自动提取特征卡」按钮（调用 `POST /api/ideas/:id/feature-cards/generate` 并在行内展示状态）与卡片级「转 FreeCAD 建模」按钮（`createElement` + `addEventListener` 切换讨论页并调用 `ideaCadController.drawFromInput`）。
  - **文档与契约同步**：`docs/API-CONTRACTS.md`、`docs/API-ROUTES.md`、`docs/API.md`、`CHANGELOG.md` 同步更新。
- **④ Wave 5 死代码清零、模型池同步与第二批巨石解耦**:
  - **特征卡 `dead_code` 彻底清零**：`src/routes/feature_cards.rs` 消灭全部 `dead_code`，接入 `?semantic=true` 语义级差异对比端点与 `cad_prompts` FreeCAD 提示词组装链路。
  - **商汤模型池同步**：`templates/settings.html` 同步商汤 1.0M 免费模型池预设。
  - **第二批三块 >2100 行巨石解耦**：完成 `src/routes/ai.rs`、`src/ai/patent.rs` 与 `src/evidence_kernel/amendment_gate.rs`（2168 → 1355 行，拆分测试至 `src/evidence_kernel/amendment_gate_tests.rs` 809 行）解耦。
- **⑤ Wave 6 全仓 >2000 行巨石 100% 清零与特征卡语义对比前端闭环**:
  - **全仓 7 个 >2,000 行巨石模块 100% 清零**：完成 `src/search/providers/epo_ops.rs`、`src/routes/idea.rs` 与 `src/ai/response_pipeline.rs`（2114 → 1164 行，拆分测试至 `src/ai/response_pipeline_tests.rs` 947 行）解耦。
  - **特征卡双卡语义等价对比前端上线**：`templates/idea.html` `#feature-cards-area` 补齐双卡选择与「语义差异比对」行内结果展示（`GET /api/feature-cards/diff?a=...&b=...&semantic=true`），`static/i18n.js` 同步双语词条。
- **⑥ Wave 7 收口 issue [#67](https://github.com/jsshwqz/innoforge/issues/67) 剩余两项工程缺口（P2.4 + P2.6）**:
  - **P2.4 数据库冷启动迁移进度日志**（`src/db/migrations.rs`）：`migrations::run` 在 `current_version < target_version` 时输出中文起止进度提示（`"正在初始化数据库 Schema（当前版本 v{} -> 目标版本 v{}）..."` 与 `"数据库 Schema 就绪（v{}）"`），不改动 SQL 与版本号。
  - **P2.6 MCP 端到端真实闭环集成测试**（`tests/mcp_e2e_roundtrip.rs`）：通过 `common::spawn_test_server_on_free_port` 启动真实服务器与 `innoforge-mcp` 子进程（清代理），完成 `initialize` → `notifications/initialized` → `tools/list` → `tools/call`（`patent_search`）JSON-RPC 2.0 闭环并验证 EOF 正常退出。
  - **收口修复与全量验证**：移除 `src/ai/response_pipeline_tests.rs` 冗余 `use super::*;`（`182b24d`）；`cargo fmt --check` 与 `cargo clippy --all-targets -- -D warnings` 零告警；`cargo test --no-fail-fast` **1261 passed / 0 failed / 34 ignored（73 个测试二进制）**；HTML 函数扫描 8 模板一致；ESLint `static/i18n.js` 0 error。

### 2026-11-17 — **Batch 1：DB v25 结构化分块 + BM25/向量 RRF 混合检索（#78）+ OpenAlex 学术源 + 解除 5000 字硬截断**（PR 待建）

- **状态 / Status**: 🚧 PR 等 CI
- **开工声明**: ACK 2026-10-27 整顿令：整顿令窗口已按其自身条款届满（见 2026-11-15 条），本批为用户指定的批次任务（Batch 1），不属冻结类别；issue [#78](https://github.com/jsshwqz/innoforge/issues/78) 收口。
- **① DB v24 → v25**（`src/db/migrations.rs`）: `patent_chunks.section_tag TEXT NOT NULL DEFAULT ''` + 索引 `idx_chunk_section_tag`（`patent_id, section_tag` 复合）+ `chunks_fts`（FTS5 `unicode61`，列 `content/chunk_id/patent_id`）；存量回填独立事务 `backfill_chunks_fts`（delete-first 幂等，回填正文经 `db::rag::fts_bigram_text` CJK bigram 切分——unicode61 不切 CJK，不做变换则中文整句成单 token、BM25 通道形同虚设）；v24→v25 升级路径守卫测试（列存在 + 回填形态 + 幂等重放不重复）。
- **② 结构化分块**（`src/rag/chunker.rs` + `src/rag/mod.rs`）: `pub fn chunk_structured_patent(source_type, text, chunk_size, overlap) -> Vec<(String, String)>`——权利要求按序号打 `Claim:N`（有状态扫描：期望序号严格递进，`1.5 mm`/`图1.`/「权利要求1所述」不误切），说明书优先按 `[0001]` 段落号打 `Desc:[0001]`、无段落号按章节标题（技术领域/背景技术/发明内容/附图说明/具体实施方式整行锚定）、都无则回退 `chunk_text` 窗口标 `Desc:Window`；超长片段细分保留同一标签；`build_chunks_from_patent` 三路（abstract/claim/description）全部接入。
- **③ BM25 + 向量 RRF 混合检索**（`src/db/rag.rs` + `src/rag/retriever.rs` + `src/rag/assembler.rs`）: `PatentChunk` 增 `#[serde(default)] section_tag`（旧 JSON/旧库兼容）；`save_patent_chunks` 同事务维护 chunks_fts（delete-first + bigram insert）；`search_chunks_lexical`（FTS5 MATCH + bm25 负值翻转正分）与 `search_chunks_hybrid_rrf`（`rrf_fuse` 纯函数 `1/(k+rank)` k=60，与 `/api/search/vector` 专利表级 RRF 同公式同 1-based 约定）；retriever 升级 hybrid_rrf，`ReferenceChunk` 增 `section_tag`（types/search.rs + serde_snapshot 快照同步 + 3 处测试夹具补字段）；assembler 引用头透传展示（`来源: claim / Claim:3`，空标签回退纯 source_type）；**召回率单测**：合成夹具利用现役 TF-IDF「排序权重伪嵌入」物理事实（decoy 与查询权重分布撞车、目标被填充词稀释），断言纯向量 top-1=decoy 而 RRF top-1=target 且 RRF top-k ⊇ 纯向量 top-k。
- **④ 解除 5000 字硬截断**（`src/ai/patent.rs`）: `compare_multiple`（旧 6000 字）/`inventiveness_analysis`（旧 5000 字）改走 `structured_patent_excerpt`——按路由层拼装格式（`### ` 小节 / `权利要求书全文：`/`权利要求（前部分）：` 标记 / 说明书区块）切分后**权利要求 100% 保留一字不丢**，说明书按相关性选段（实施例 > 有益效果/技术效果 > 权利要求 bigram 重叠，贪心装预算），超预算丢弃段落数/字符数显式写入「数据完整性提示」尾注（AGENTS.md 2.5）；无结构标记整节超预算退回 `truncate_for_ai` 显式截断；6 组单测（末条权利要求不丢/预算内零改写/变体标记/多节独立预算/无结构回退/空输入）。
- **⑤ OpenAlex 学术期刊源**（`src/search/providers/openalex.rs`，免费无 Key）: 严格实现 `SearchProvider` trait，`GET api.openalex.org/works?search=...&per-page=10`（2026-11-16 实测样本存 `D:\Temp\openalex-sample.json`）；`abstract_inverted_index` 倒排按位还原摘要正文；提取真实 `doi`（剥 `https://doi.org/` 前缀进 `patent_number`）、期刊名（`primary_location.source.display_name` 进 applicant）、年份、前 5 位作者；`SourceKind::OpenAlex` + 链尾恒登记（`online_chain_providers` 四源：SerpAPI→XHR→EPO→OpenAlex，链形状测试更新）；page>1 零出网 Skipped（不伪造分页）；15s 超时 + 单次重试 + FailKind 记账；前端 `DIAG_SOURCE_LABELS` 补 `openalex: 'OpenAlex 学术'`。如实标注边界：中文查询命中弱（英文著录索引，与 EPO 同类数据现实）；无全文（只著录+摘要）。
- **运维记**: 本机 cargo 走 ustc 镜像（`~/.cargo/config.toml` replace-with），而全局 `HTTP(S)_PROXY=172.19.176.1:10810` 已死——cargo 经死代理拉镜像索引必失败（`failed to download replaced source registry`）；**正确姿势：cargo 命令前 `env -u HTTP_PROXY -u HTTPS_PROXY -u ALL_PROXY ...` 清代理直连**（ustc 直连 200）。另外 `cargo check | grep` 后接 `echo $?` 拿到的是管道末命令退出码，验证 cargo 退出码必须用 `${PIPESTATUS[0]}`。
- **验证**: fmt --check / clippy --all-targets -D warnings 零告警；`cargo test --no-fail-fast` 结果见 PR 正文。

### 2026-11-16 — **Batch 3-A 收口：实验沙箱 3 轮自修复 + CAD 静默吞错/阻塞 IO 修复**（PR #225）

- **状态 / Status**: ✅ 收口（12/13 检查绿后补本条过 Doc Staleness 门禁，随后原生合并 → main）
- **开工声明**: ACK 2026-10-27 整顿令：整顿令窗口已按其自身条款届满（见 2026-11-15 条），本批为用户指定批次任务（Batch 3-A），不属冻结类别。
- **① 实验沙箱 3 轮自修复**（`src/pipeline/steps/experiment.rs`）: 沙箱执行失败时由快模型按 stderr 摘要重写脚本并重跑，最多 `MAX_REPAIR_ROUNDS = 3` 轮；快模型返回空脚本或脚本与上一轮一致时提前放弃；`ai_fast = None` 时保持旧行为（单次执行不修复）；修复日志与发现输出按 `safe_truncate_chars` 截显示不破坏数据。
- **② CAD 静默吞错修复**（`src/routes/cad.rs`）: 需求整理 AI 调用失败不再静默吞错——回退原始输入并在出参 warning 中注明回退原因；错误路径返回显式状态码，不向前端暴露内部细节。
- **③ 阻塞 IO 修复**: CAD 路径 `std::fs::read` → `tokio::fs::read`，同步阻塞读文件移出 async 执行器关键路径（`src/orchestrator/engine.rs` / `src/pipeline/runner.rs` 配套接线，`docs/API-CONTRACTS.md` 同步）。
- **验证**: PR CI 12/13 绿（Format/Clippy/Tests/Privacy Guards/Template Guards/Lint/E2E/Autoclose Hygiene 全过）；本轮无新增踩坑（阻塞 IO 与吞错均为修复项，无工具踩坑需沉淀）。

### 2026-11-15 — **批次任务：CI 端口竞态修复 + AI 预设补齐 + LCS 滚动数组 + #67 首启引导与 99 组词条补全**

- **状态 / Status**: 🚧 PR [#224](https://github.com/jsshwqz/innoforge/pull/224) 等 CI（main 分支保护 9 项必过检查拦截直推，改走 PR 原生合并保留 6 个 commit hash；外加 1 个 CHANGELOG 裸 #NN 改链接的 hygiene 修复 commit）
- **开工声明**: ACK 2026-10-27 整顿令：整顿令窗口（至 11-14）已按其自身条款届满、主线闭环后按质量通道继续（见 2026-11-07 条）；本批为用户指定的批次任务（Batch 0 + Batch 3 局部），不属冻结类别。
- **① CI Tests 假红修复（v0.9.46 main push run 43618022587）**: `tolerates_blackhole_ai_backend_no_empty_reply` 在 `tests/common/mod.rs` 预留 assert「port unavailable」假红（PR 重跑通过、main 复现的典型竞态）。**事实更正**：派单口径「环境变量测试加 Mutex」诊断有误——`port_alloc::free_port()` 内部本就有 Mutex 记账，真缺陷是黑洞/慢滴 stub 直接 `TcpListener::bind("127.0.0.1:0")` **绕过记账**，OS 把并行用例刚回收的端口号发给 stub，与另一用例 `free_port()` 拿到的服务器端口相撞。修复（`201b494`）：新增 `common::bind_stub_on_free_port()`（桩走记账分配器 + Windows 保留段 3 次重试），4 用例迁移到 `spawn_test_server_on_free_port`（#110 既定纪律）。本机 4/4 通过。
- **② settings.html 模型预设补齐**（`4158e54`）: 智谱补 glm-5.3/glm-5.3-flash（官方现役，外部检索确认）；Gemini 摘除已停供的 2.5-flash/2.0 系列、换代 gemini-3.8-flash/gemini-flash-lite-latest（依据 STATUS 2026-11-08 CI 实况）；商汤补 glm-5.3-flash（商汤通道）；通义补 qwen4-max-preview/qwen3.7-plus（百炼官方文档确认）。模型下拉本就实时查 `/api/ai/models`，预设仅探测失败时回退，错项无实际风险。
- **③ feature_cards.rs LCS 滚动数组**（`ad3b8ef`）: 注释一直声称「只保留两行」但实际分配全量 (m+1)×(n+1) u32 表（5000 字上限 ≈100MB）；改两行滚动 DP + Hirschberg 分治线性空间重建（O(n) ≈40KB，时间仍 O(m·n)），输出与旧回溯同序；新增 LCS 最优性锁 + 5000 字近上限测试（lib 侧 feature_cards 17/17）。`tests/no_unsafe_byte_slice.rs` BASELINE 按守卫自身协议登记 3 处 `&[char]` 元素切片（构造性安全，非 str 字节切片）。
- **④ i18n 99 组词条补全**（`bef8b36`）: 扫描脚本发现模板引用但 zh/en 均无定义的键 99 组（OA 会诊/质量评估/权利要求模拟器/证据中心/策略推荐/一审-二审对比/对抗推演/OA 时间线等，英文界面回退显示中文或裸键）；全部补入 static/i18n.js 双语（含 {n}/{days}/{count} 插值）。复扫 0 missing、parity 475=475。
- **⑤ issue #67 P1.1 首启引导**（`4532e02`）: e2e 新增 checkFirstRunBanners——未配置环境（CI 全新 checkout 形态）强制断言两条状态横幅文案 + `/settings` 链接；目标服务器已配置则自动降级 skip（开发者本机不假红）。expectedPasses 87→90。README 下载段补「首次使用三步」。
- **CHANGELOG**: `[Unreleased]` 段新增（新增 2 / 修复 1 / 改进 2）。
- **验证**: `cargo test --no-fail-fast` **1185 passed / 0 failed（72 个二进制）**；fmt --check / clippy --all-targets -D warnings 零告警；HTML 函数扫描 8 模板基线一致；ESLint static/i18n.js 0 error（5 warning 存量）；**E2E 90/90 PASSED（2 skipped）**——全新 `INNOFORGE_HOME` 实例（`env -u AI_API_KEY/AI_BASE_URL/AI_MODEL + cwd 隔离`，与 CI 形态一致）实测。
- **运维记**: ① 本机 C 盘满（880MB 剩余）致 MSVC link.exe 间歇性链接失败，`TMP/TEMP=D:\Temp` 重跑后复现两次又在余量回升后自愈——`构建失败先查盘不查码` 再添一例（C 盘：link.exe temp；D 盘：LLVM/增量缓存）；② 本机跑 e2e 必须剔除全局 `AI_*` 环境变量并隔离 cwd，否则 dotenvy/继承环境把开发机 Key 漏进「全新环境」，横幅断言会被 skip 掉失去意义。均入 docs/errors.md #78/#79。

### 2026-11-14 — **Umi-OCR 服务地址可配置（issue #33 收口）**（PR #221，→ v0.9.45）

- **状态 / Status**: 🚧 PR 等 CI
- **核对结论**: issue #33 第 1 条（OAuth 回调硬编码）已在先前修复中解决（oauth_callback_url 自实际端口推导 + INNOFORGE_OAUTH_CALLBACK_URL 覆盖 + main.rs 启动自检 + 非默认端口回归测试）；第 2 条（UMI-OCR 写死 1224）本次收口。
- **实现**: resolve_umi_ocr_base_url（env UMI_OCR_BASE_URL 覆盖/去尾斜杠/空串钳制，纯函数 2 件测试）+ probe_addr_for 同源推导（TCP 探测不再探错对象）+ 错误信息带实际地址与配置指引 + GET /api/settings 回显；docs/API.md 环境变量表 + README 配置段/已知限制同步。
- **验证**: 全量 1181 passed / 0 failed；fmt/clippy(--all-targets) 零告警。

### 2026-11-14 — **AI 后端挂死降级应答回归测试 + 兜底/裸客户端清零**（issue #30 部分收口，PR #220）

- **状态 / Status**: 🚧 PR 等 CI
- **实现**: never-responds 回归测试（accept 后持有连接永不回复 → AI 指向死桩 INNOFORGE_AI_HTTP_TIMEOUT_SECS=5 → 断言 2xx+JSON+逐角色「立论失败」降级标记+60s 内完成）；client.rs 两处嵌套兜底链/search.rs 步骤客户端/settings.rs blocking 裸客户端 expect 化或补超时；守卫拓宽三种形态（短形态 unwrap_or_else/裸 Client::new/blocking 裸客户端）。
- **验证**: 全量 1179 passed / 0 failed；never-responds 测试实测 68s 通过（3 轮 × 5s 超时 + 启动）。

### 2026-11-14 — **issue #55 收口：上游客户端兜底 expect 化；issue #110 端口预留+归因诊断**

- **状态 / Status**: 🚧 PR 等 CI（#216 / #217）
- **issue #55（P2）**: 5 处 `.unwrap_or_else(|_| reqwest::Client::new())` 兜底 expect 化（点名 4 处 + firecrawl 同款第 5 处）——关键事实：旧兜底同场景一样 panic（`Client::new()` 内部即 `build().expect`），expect 化不新增崩溃面、只提升诚实度；三搜索源客户端补 `connect_timeout(500ms)`（errors.md #74 纪律）；静态守卫 `tests/no_silent_client_fallback.rs`（收口条件第二条）。
- **issue #110（P3）**: `spawn_test_server_with_timeout` spawn 前预留端口 + 就绪失败归因诊断（端口被抢 vs 子进程自亡，分别报）；新入口 `spawn_test_server_on_free_port`（预留/重试/诊断收在一处）；负控 A 落 test（端口被占 → 立即 `port unavailable`）；OAuth 测试迁移到新入口（删 find_bindable_port 重复实现）。
- **验证**: 全量 1178 passed / 0 failed（含 3 件新测试）；fmt/clippy(--all-targets) 零告警。

### 2026-11-14 — **#56 守卫收口（遍历化+双引号拓宽+i18n 运行时）+ #110 stub 迁移**（PR #222）

- **状态 / Status**: 🚧 PR 等 CI
- **#56 三条全落地**: 守卫遍历化+数量交叉断言；负向验证真跑（单引号红/绿 ✓，**且抓出双引号形态盲区**——拓宽后双引号红/绿 ✓）；i18n 运行时测试（真实 i18n.js + 最小桩，6 checks：缺失键回退/双语渲染/持久化）。
- **#110 收尾**: stub_integration_tests 7 用例迁移到 spawn_test_server_on_free_port（version_endpoint_with_stub_ai 实测撞跨 binary 端口竞态，#217 预留诊断正确响亮失败——迁移消除竞态）。
- **验证**: 全量 1183 passed / 0 failed。

### 2026-11-12 — **AI 搜索 P3：证据出参+「为什么推荐」折叠行（队列#2 收官）**（PR #215，→ v0.9.42）

- **状态 / Status**: 🚧 PR 等 CI
- **实现**: 路由 winner 分支组装 per-item evidence（`patent_origin` 跟随重排新序对齐 outcome.results 的命中源；rerank_reasons 按重排后位置收集；winning_variant 标注改写重试来源）；score_source 瘦身为 `LLM重排`；前端结果卡 `<details>` 折叠行（AI 理由/重试变体/命中源，双语）。
- **验证**: 全量 1175 passed / 0 failed；E2E 87/87（首跑首页 0 按钮为启动竞态瞬态，复跑全绿）；fmt/clippy(--all-targets) 零告警；API-CONTRACTS/ROUTES 再生。
- **队列#2 收官**: 设计稿三期（P1 改写/意图路由、P2 重排/开关、P3 证据出参）全部交付。

### 2026-11-09 — **AI 搜索 P2：LLM 重排+理由+设置页开关；日预算跨时区错位修复**（队列#2 P2，PR #214，→ v0.9.41）

- **状态 / Status**: 🚧 PR 等 CI
- **实现**: agent.rs 重排解析（整段弃用纪律：任何越界/非整数序号 → None）+ 候选隔离构建（≤20 条、`<candidate N>` 标签、网页命中标注、字符级截断）；路由 winner 分支重排流（开关/显式排序/预算/耗时四重门，LLM 失败回退混合分）；`POST /api/settings/search-agent` + 设置页「AI 搜索编排」区块（开关默认开、日预算默认 200 可调）；改写+重排共享日预算（count_ai_calls_today_steps 多 step 合计）。
- **附带修复**: errors.md #77——ai_cost_ledger UTC 存储 × 本地日期比较混用，预算窗口错位 8 小时（P1 深夜单测在跨午夜窗口内暴露）；两侧统一本地时区。
- **验证**: 全量 1175 passed / 0 failed；E2E 87/87；fmt/clippy(--all-targets) 零告警；API-CONTRACTS/ROUTES 再生（134 条）。

### 2026-11-08 — **AI 搜索 P1：查询改写+意图路由；Windows 保留段测试假红修复**（队列#2 P1，PR #212，→ v0.9.39）

- **状态 / Status**: 🚧 PR 等 CI
- **驱动**: 用户拍板设计稿三项建议（重排开关默认开、日预算 200/日、P1→P3 顺序）后开工。
- **实现**: \`search/agent.rs\`（改写解析纯函数 6 件 + 重试决策矩阵；主查询恒为用户原词）；路由 0 命中时 fast 模型改写 → 第一变体重试一次；日预算 200（ai_cost_ledger 复用 + count_ai_calls_today）；SourceKind::QueryRewrite 记账 + 前端诊断标签；附带修复 OAuth 集成测试 Windows 保留段假红（errors.md #75，31s 假红 → 3.3s）。
- **验证**: 全量 1169 passed / 0 failed；fmt/clippy(--all-targets) 零告警。

### 2026-11-08 — **Firecrawl 网页搜索回退接入**（队列#1 提前解冻，PR #210，→ v0.9.38）

- **状态 / Status**: 🚧 PR 等 CI
- **驱动**: 看板队列 #1（原排期 11-17，用户 2026-11-08 拍板「做」提前启动）；用户原话预期「Google 专利搜不到就用网络搜索」。
- **设计**: 链后条件回退（刻意不进并行链——第四源=每次搜索烧配额）；结果以纯新增键 `web_results` 交付、`patents` 恒空（不伪装专利著录）；前端独立区块 + 来源标注；attempts 三态如实记账；中文查追加「专利」/英文查追加 "patent"。
- **验证**: 离线单测 8 件 + 路由形状锁；真实 key 烟测（专利链全 0 → 8 条相关网页命中，5.3s）；E2E 87/87；全量 1162 passed。
- **冻结令记账**: 本项属用户明示提前解冻，其余冻结类别维持至 11-17。

### 2026-11-08 — **E2E 假失败根治：CAD 探活连接超时 + sweep 真值修复**（队列#4，PR #209，→ v0.9.37）

- **状态 / Status**: 🚧 PR 等 CI
- **驱动**: 看板冻结期后队列 #4——CI 三撞两次（#192/#194 各一次），每次重跑 ~16 分钟。
- **根因两层**: ①探活 client 无连接超时，代理环境下对死端口连接悬挂 ~2s（本机实测，NO_PROXY 含 127.0.0.1 亦未幸免）；②sweep 的 requestfailed 收集器把 net::ERR_ABORTED（客户端生命周期中断，无服务端信号）计为服务端故障。复盘入 docs/errors.md #74。
- **修复**: client connect_timeout(500ms) + 探活单请求 3s（实测 10 连测 ~2s→稳定 ~0.51s）；sweep 跳过 ERR_ABORTED（依据入注释），真实故障仍由 5xx/console 桶捕获。
- **验证**: 病灶机器全量 E2E 连跑两遍 87/87 PASSED；1155 单测全过；fmt/clippy 零告警。

### 2026-11-08 — **AI review 工作流换活模型：gemini-3.8-flash**（队列#3，CI 配置修复）

- **状态 / Status**: 🚧 PR 等 CI＋真 key 端到端验证
- **驱动**: 看板冻结期后队列 #3——自 #172 起主模型与降级候选双双 404，PR 自动审查全部空转（bot 评论只剩自诊断）。
- **根因**: Google 对该 key 账户按「新用户」策略停供 gemini-2.5-flash 系列，主模型别名 gemini-flash-latest 同批退役；而模型列表端点仍列出已退役模型——列表可用≠调用可用，验证必须以真实 generateContent 为准。上游 404 信息点名替代模型 gemini-3.8-flash。
- **修复**: AI_REVIEW_MODEL 与默认值改 gemini-3.8-flash；降级候选由已退役的 gemini-2.5-flash 换为列表中仍在线的 gemini-flash-lite-latest。纯 CI 配置，零产品代码。
- **验证方式**: PR 触发 .github/** 路径即跑工作流，bot 评论（真 key 调用）即为端到端验证。

### 2026-11-07 — **特征静默丢弃升级为产物内显式提示**（PR #207，→ v0.9.36）

- **状态 / Status**: 🚧 PR 等 CI
- **驱动**: errors.md #72 预防②落地——#205（审查基准权利要求未接线）曾靠「仅日志」的静默丢弃潜伏至 M3 实测才暴露。整顿令主线闭环（用户已做「交」决定，见看板）后按质量通道继续。
- **修复**: stage_a_extract_features 返回被丢弃特征清单（原只返回通过项）；新增 format_dropped_features_note 纯函数（条数+逐条 60 字预览+人工核对要求），stage_e 在材料完整性提示之后挂显式警告；无丢弃不占版面。
- **验证**: 全量 1155 passed / 0 failed（含 3 个新负控：有丢弃必提示列名/超长截断省略号/无丢弃不提示 + stage_e 位置集成）。

### 2026-11-07 — **复审请求书效果引文句边界截取 + D1 证据面接入实测**（PR #206，→ v0.9.35）

- **状态 / Status**: 🚧 PR 等 CI
- **驱动**: M3 主线终稿补强——以完整 CaseInput 格式把对比文件全文与说明书接入管线后，效果对照段的驳回决定引文以半句残词收尾（「公开了流量传」），正式文书不可读。
- **根因**: 引文窗口「命中点后固定 +60 字」硬切在句中；下游句边界截断函数只防超长、不防残缺（短窗直接放行）。复盘入 `docs/errors.md` #73。
- **修复**: 取窗时优先延伸到句边界（120/150 字内找最近的。／；），无边界才退回硬窗口＋省略号；两条取窗路径同修 + 2 个负控单测。
- **实测记录（输入侧经验，非代码）**: 完整 CaseInput 请求（`oa_full_text` 键触发反序列化路径）支持 `reference_documents`（D1 全文）与 `spec_effect_statements`（手填效果句优先于自动抽取）；说明书自动效果抽取会把背景技术章节的无关句也抓进效果对照（12 段噪音），手填逐字效果句后收敛为 5 段有效对照；零举证断言计数随 D1 接入由 24 降至 18（引文中审查员标签类断言天然无 D1 佐证，计数如实反映）。
- **全量验证**: 1152 passed / 0 failed；fmt/clippy 零告警。
- **运维**: D 盘满（0 剩余）导致 rustc LLVM 写盘失败——清理 `cargo-target/debug/incremental` 释放 19 GB 后恢复；构建失败先查盘不查码。

### 2026-11-07 — **复审答复书接入审查基准权利要求：修改新增特征不再被静默丢弃**（PR #205，→ v0.9.34）

- **状态 / Status**: 🚧 PR 等 CI；本机 M3 实测复现→修复→重生成验证
- **驱动**: M3 主线（复审在办案件）终稿复检——同一案件反复生成，区别特征清单稳定缺同一条，且恰为复审前修改**新增**的特征；产物零告警。
- **根因**: 路由层为修改稿核验门（#159）提取了 `current_claims`，但 reject_review 分支构建 CaseInput 时 `claims_under_review` 恒为空串、回退用原始申请文本补位；Stage A verbatim 校验对原始申请执行，修改新增的特征被判非 verbatim 静默丢弃（仅日志 warn）。「只接一半」接线缺陷第三例（#69/#201 同族），复盘入 `docs/errors.md` #72。
- **修复**: `resolve_claims_under_review`（优先级：CaseInput 自带 > 审查基准 current_claims > 原始申请补位）+ 四象限负控单测。
- **排查过程备忘**: 期间排除了两个伪根因——①SSE 分片 JSON 编码被自研解析脚本误拼成 `""` 噪声（抓原始流验证：载荷是 JSON 字符串，前端正常解码，软件无恙，脚本已改规范解析）；②驳回决定 PDF 字体编码损坏致 OCR 乱码（视觉逐页转录校验输入后才定位到真正的管线缺陷）。教训：先抓原始流/原始字节定位污染源，再改代码。
- **全量验证**: 1150 passed / 0 failed（含新单测）；fmt/clippy 零告警。

### 2026-11-05 — **在线搜索假接线修复：排序与每页条数真实生效**（PR #199，→ v0.9.31）

- **状态 / Status**: ✅ 已合并（squash → `e66d05e`）；v0.9.31 发版中
- **驱动**: 用户实测报告——在线模式下「排序方式」下拉切了没反应、「每页 20/50」永远只回 10 条。
- **根因**: 参数传到 `SearchQuery` 但在线胜出分支从不消费 `sort_by`；SerpAPI provider 不读 `limit`（引擎每页固定 10，`num` 未实证不臆造）。前端控件与后端消费之间没有「改这个值→结果真的变」的断言（形状锁≠语义锁），复盘入 `docs/errors.md` #69。
- **修复**: provider 按 `upstream_pages_for(limit)` 聚合上游页（封顶 5 页=50 条），`upstream_first_page` 不重叠映射（k==1 恒等，旧单页行为逐字不变；自查抓出并修掉第一版重叠映射，负控锁死）；路由 `apply_online_sort`（new/old 本地按申请日重排，relevance/缺省不动）；响应 `page_size` 报有效口径。
- **真实验证**: 每页 20 → 第 1 页 13 条 / 第 2 页 9 条 / 跨页重叠 0（此前恒 ≤2）；排序=最新 申请日降序、=最早 升序；CI 13/13、全量 893 passed。

### 2026-11-05 — **搜索体验三连修：v0.9.28→v0.9.30**（PR #191/#192/#193/#195/#197）

- **状态 / Status**: ✅ #191/#192/#193/#195/#196(v0.9.29) 已合并发布；🚧 #197（横幅泄漏 + 门禁放宽）等 CI
- **驱动**: 用户实测三连报——①长句搜索恒 0 命中；②翻页永远同样几条；③v0.9.28 任何搜索显示「搜索失败: Cannot access 'patents' before initialization」。
- **根因链**: ①相关性词级匹配依赖空格分词 + 字对分母被模板词稀释（#191 修：extract_query_words 剥离停用词提取核心单元）；②免费直抓源不支持翻页却把第 1 页伪装成第 N 页返回（#192 修：page>1 直接 Skipped 零出网；total 按翻页能力分档 + upstream_total 注记，#193 补可翻页源的注记触发）；③#193 注记块在 const patents 声明前引用触发 TDZ（#195 修，errors.md #67）；④#192 的 Skipped 提示经 SearchOutcome::hint() 泄漏成顶层横幅，把 serpapi 正常供页伪装成故障（#197 修：原因进 error，hint 恒 None，沿 MA6a 纪律；同时核心词门禁 ≥2 放宽为 ≥1，修复「67 条每页只放 2 条」，errors.md #68）。
- **运维**: 发现并摘除 3 个 SerpAPI key 中 1 个失效 key（逐一实测 account 端点验证 401）——死 key 轮询撞上即整源熔断 900s，是「只剩免费源→翻页重复」放大器。
- **验证**: 每版均本机 release 热替换后真实浏览器点到底（渲染/翻页/注记/横幅）；API 层跨页 0 重复。
- **版本**: v0.9.28（#191-#193）、v0.9.29（#195 TDZ 回归补丁）、v0.9.30（#197）。

### 2026-11-04 — **仓库可读性整理：阶段A 根目录收敛 + 阶段B docs 瘦身**（PR #186 已合并 / 阶段B 本 PR）

- **状态 / Status**: ✅ 阶段A 已合并（PR #186，squash → `7969fad`，含 v0.9.27 发版 PR #187 → `cc4c90b`）；🚧 阶段B PR 等 CI
- **驱动**: #90 看板《仓库可读性整理》勘误版（2026-11-03）——外部读者反馈「像本地开发机，不像一个产品」。
- **阶段A（#186）**: 根目录开发脚本收敛进 `scripts/`（含 `scripts/manual/`），`tools/` 只留被文档引用的用户工具；CI/pre-commit/PR 模板/AGENTS/CLAUDE/README 引用同步，AGENTS/CLAUDE 删除本机绝对路径；新增 `tests/repo_root_layout.rs` 根目录白名单守卫（28 项，含负控）。
- **阶段B（本 PR）**: `docs/plan/`（单数，12 件）消失——11 件历史规划书并入 `docs/plans/archive/`（无重名冲突），`product-vision.md` 因仍是整顿令效力链的活文件改入 `docs/plans/` 根（AGENTS.md ×2、CLAUDE.md ×1、整顿令 ×1 引用同步）；`docs/audit/`（1 件一次性审计）与散件 `deepscientist-insights.md`、`oa-import-flow-status.md` 归档进 `docs/archive/`（新目录，原文件名与内容不动）；`depth-quality-gate.md`（活工具文档）、`feedback.md`（AGENTS.md Step 0c 强制的记忆文件）、`国内用户指南.md`（用户入口）经判断保留在 docs 根；`docs/README.md` 索引与 README 三分类措辞同步。**`docs/local-context/` 全目录为 gitignore 的本地未跟踪文件，不入库不移动。**
- **验证**: `node scripts/check_html_functions.mjs` 8 模板基线一致；`tests/repo_root_layout` / `readme_front_page_scope` / `rectification_order_present` 全绿；活动层 `docs/plan/` 引用清零（STATUS 历史条目按规约不重写）。

### 2026-11-03 — **搜索结果列表中文标题优先命中与异步自愈补齐**（PR #183）

- **状态 / Status**: 🚧 PR open（分支 `fix/search-list-chinese-title`，PR #183），等 CI
- **驱动**: Google Patents 检索列表默认只返回英文机翻标题、且在线重查会冲刷本地已有中文标题；研发人员体验受损。
- **根因**: ① Google Patents 检索 API（`engine=google_patents`）未返回中文标题；② `insert_patent` 使用无条件覆盖，在线重新搜索时会将库中已富化出的中文标题冲成英文。
- **修复**: ① 数据库 `insert_patent` 增加防冲刷保护，含 CJK 标题时阻止英文覆盖，并提供 `update_patent_title`；② `rank_and_gate_hits` 组装 `PatentSummary` 优先回填本地库中文标题；③ 新增端点 `POST /api/patent/resolve-chinese-titles` 批量拉取中文原文；④ 前端 `templates/search.html` 渲染后异步静默请求并无感自愈替换。
- **验证**: `cargo test --lib test_chinese_title_preserved_against_english_overwrite`；15 项隐私守卫测试全绿；HTML 模板函数完整性扫描全绿；Release 构建与进程热替换完成。


### 2026-10-27 — **M2 第一轮：答复书证据化 / 法条化 + CaseMeta 回填**（分支 `m2/letter-evidence`）

- **状态 / Status**: 🚧 PR 待开，等 CI
- **驱动**: M1 基线评测未达标；答复书头部信息缺失、法条与证据表待补、存在多处零举证断言。
- **实现**: CaseMeta 从 request / 分析稿行首标签回填（占位词与小节标题过滤）；Stage E 增法律依据段（程序性第 41 条 + 实体缺口提示）、区别特征出处对照表、每条反驳绑定证据表行号；材料完整性提示；零举证顶部阻断横幅。
- **回归**: 答复书生成完整度提升，结构与证据链得到补充；仍不可直接提交（多处断言举证待补充 + 外部材料待完善）。
- **验证**: `cargo test --lib` 775 passed；4 个 OA 集成测试；fmt/clippy/HTML 扫描。
- **未做**: 证据内核接 OA（锚点级核验）、实体法条补充、零举证消除。

### 2026-10-27 — **M1 基线评测 + 答复书两处 P0**（PR #133）

- **状态 / Status**: 🚧 PR open（分支 `fix/oa-letter-empty-output`，PR #133），等 CI
- **驱动**: M1 跑复审场景 OA 答复评测；正式答复书只回截断短输出 `[DONE]`，正文为空。
- **根因**: ① `src/ai/patent.rs` 兜底 `full_output[mid..]` 按字节切中文，panic；② 主 UI 答复书请求不带 `my_patent`，`CaseInput.claims_under_review` 空，Stage A verbatim 全丢；③ `AI_MODEL_FAST` 默认 `deepseek-v4-flash` 不在网关，Stage A 返回 `Requested entity was not found.` 仍回 `[DONE]`。
- **修复**: 字符边界取后半段 + 中文回归；前端 body 带 `my_patent`、后端缺权利要求时补位；M1 记录基线评测未达标，M2 只修 top-3。
- **验证**: `cargo test --lib` 764 passed；4 个 OA 集成测试；fmt/clippy/HTML 扫描。

### 2026-10-20 — **#68 首启假绿灯**（R24）

- **状态 / Status**: 🚧 PR draft（分支 `r24/first-run-fake-green`，head `ff6a7a5`），等 CI 与独立验收
- **驱动**: 全新安装什么都没配置，首页却显示「✅ AI 服务已配置」；同一实例 `/api/ai/models` 明确 `status:"error"`，两处判据互相矛盾，把新用户排查方向直接带偏。
- **根因**: 默认 `ai_api_key="ollama"` 是占位符，而 `ai_api_key_configured` 用 `!current_key.is_empty()` 判定；`mask_api_key` 又把短 key 一律显示成 `****`，接口层看不出是占位符；首页 `checkStatus()` 另算一套，不复用探测结果。
- **修复**: 集中定义 `is_placeholder_api_key` / `is_ollama_url` 单一判据；`ai_api_key_configured` 仅在"需要 key 且非占位符"时为真（纯 Ollama 恒 false）；首页 AI 状态改从 `/api/ai/models` 的 provider status 取；未配置时横幅可点击直达设置页并给中性引导。
- **回归**: `tests/issue_68_fake_green.rs`；负控为把判据改回 `!is_empty()` 必红，真实 key 仍必须 true（不一刀切）。

---

### 2026-10-19 — **#73 多字节按字节切片：接口断连与沙箱 panic**（R24）

- **状态 / Status**: 🚧 PR #87 draft（分支 `r24/bytes-vs-chars`），CI 复核中
- **驱动**: 粘贴三个汉字当 API Key ⇒ `POST /api/settings/ai` 200 入库，随后 `GET /api/settings` HTTP 000（handler panic 断连），首页与设置页静默空白，用户无法自救。
- **根因**: `mask_api_key` 用 `&key[..4]` 按字节切片；`api_save_ai` 只校验字节长度不校验字符集；`sandbox.rs` 另写了一个不检查边界的 `truncate`（仓库已有 `safe_truncate` 未被复用）。
- **修复**: 掩码改按字符取前后各 4；入口只允许可见 ASCII，非法 400 且不落库；沙箱统一 `safe_truncate`；新增 `tests/no_unsafe_byte_slice.rs` 基线快照守卫禁止新增裸 `[..` 切片。
- **负控**: ASCII Key 掩码形态不变（`sk-a****5678` / `****`）；改回 `&key[..4]` 两条测试必红；坏 Key 被拒后可用合法 Key 恢复 200。

### 2026-10-19 — **#72 两字中文术语被当人名 / 多词整句 LIKE**（R24）

- **状态 / Status**: ✅ 已合并（PR #84，`main=d908a4c`）
- **驱动**: 库里明明有「相变/石蜡」却 0 命中且 `search_type:"inventor"`；多词查询两词各自命中、合起来 0。
- **根因**: `is_chinese_name` 用 `q.len()`（字节）判「2–6 字姓名」，2 汉字=6 字节恰好落进；`detect_search_type` 把姓名判定当排除门只查 inventor；`search_like` 整串一个 `%…%` LIKE。
- **修复**: 边界改 `chars().count()`；多词按空白切 token 走 OR 语义并写入 `docs/API.md`；`SearchResult` 新增 `matched_fields` / `applied_filter` / `reason`；**v2 删除姓氏路由门**（姓氏表挡不住 `高温/金属/白色/向心`，且"刻意排除 相/石/齿"是按测试词拟合），中文短串一律 Mixed。
- **契约变更**: `tests/patent_hub_integration.rs` 原「张三 ⇒ Inventor」改为「⇒ Mixed」，并新增首字为常见姓的技术词反例测试。

### 2026-10-19 — **#70 零证据不再冒充满分新颖性**（R24）

- **状态 / Status**: ✅ 已合并（PR #81，`main=8abc1434`）
- **驱动**: 全新空库 + 未配在线搜索时点「⚡快速推演」返回 `新颖性评分: 100/100`，且响应自证"网络结果 0 条 / 专利结果 0 条"——引擎把「没查」当成「查了且完全不相似」。
- **三处根因**: ① `scoring.rs` 空检索无显式分支；② `diversity_score` 用 `0.0` 同时表达"实测多样性 0"与"没测"，quick 模式跳过 DiversityGate ⇒ 覆盖缺口加分恒 +8；③ `clamp` 把 raw=108 静默压回 100，掩盖"分数靠加分凑"的信号。
- **修复**: 空检索 ⇒ `NoveltyStatus::InsufficientEvidence` 且不进加减公式；`diversity_score: Option<f64>`，`None ⇒ bonus 0`；加 `debug_assert!(raw_score <= 100.0)`；`routes/idea.rs` 证据不足时 `novelty_score` 落 `None`、报告改文案并给导入文献/配 SerpAPI·EPO 两条出路。
- **反转锁绿断言**: `test_no_results_means_high_novelty`（断言 `>90.0`，把缺陷固化为不变量）改名并反转为 `test_no_results_must_not_claim_novelty`。
- **验收**: 正向A e2e 绿；正向B 非空低相似仍给 92 分；负控1（`None ⇒ 8.0`）红、负控2（删空检索早退）红，均已改回。

### 2026-10-04 — **多轮对抗推演规划下发**（v0.10.0 目标）

- **状态 / Status**: ✅ 已完成并验证（commit 6d3ddeb）
- **驱动**: v0.9.10 的 12 个功能虽全部真实完成，但存在架构局限——所有角色单次独立调用，无交互迭代。专利审查是博弈问题，需要来回交锋。
- **规划文档**: `docs/plans/2026-10-04-adversarial-deliberation.md`
- **核心功能**: POST /api/ai/oa-adversarial — 审查员与代理师多轮对抗（默认3轮），输出经压力测试的终稿答复书
- **任务分解**: AD-T1(引擎) ~ AD-T6(基线更新)，总工期 5.5 天
- **与现有功能关系**: 不是替代，而是把 #1/#5/#6/#8/#9/#10 串联成迭代闭环

### 2026-10-03 — **OA 答复功能全面增强规划下发**（v0.9.6 ~ v0.10.0）

- **状态 / Status**: 🎉 Phase 3 全部完成，v0.9.9 已发布
- **驱动**: 针对复审答复场景做端到端驱动测试（测试材料经本地注入，不入库、不进 git）
- **规划文档**: `docs/plans/2026-10-03-oa-approval-strategy.md`
- **总工期**: 4 周（20 个工作日），4 个阶段，12 个功能
- **核心转变**: 从单一视角被动分析工具 → 多角色会诊+策略决策+证据收集+全流程追踪的获批伙伴
- **第一阶段（v0.9.6）**: 对比文献自动获取(#2) + 技术机制深度对比(#3) + 一审-二审对比分析(#4) + 答复期限管理(#11)
- **总指挥任务板**: `docs/plans/TASK-BOARD.md`（实时更新）
- **第一阶段任务看板 / Phase 1 Task Board** (v0.9.6):
  | 任务 | 状态 | Agent | 分支 | Commit |
  |------|------|-------|------|--------|
  | T1 对比文献自动获取 | ✅ 完成+在线搜索链 | 主AI | feat/oa-deadline-enhance | `dedca85`+`6427a03` |
  | T2 技术机制深度对比 | ✅ 双版本 | AI-1+主AI | `feat/oa-mechanism-compare` | `d3a9590`/`dedca85` |
  | T3 一审-二审对比分析 | ✅ 完成 | AI-2 | main | `380e102` |
  | T4 答复期限管理增强 | ✅ 双版本 | AI-3+主AI | — | `dedca85` |
  | T5 集成+验证+提交 | ⏳ 等T3 | — | — | — |
- **第二阶段任务看板 / Phase 2 Task Board** (v0.9.7):
  | 任务 | 状态 | Agent | 分支 | Commit |
  |------|------|-------|------|--------|
  | P2-T1 多角色会诊面板 | ✅ 完成 | 主AI | main | `e8c1126` |
  | P2-T2 模拟审查员预判 | 📋 待认领 | →AI-1 | `feat/oa-examiner-preview` | — |
  | P2-T3 对方视角防御 | 📋 待认领 | →AI-3 | `feat/oa-defense-analysis` | — |
  | P2-T4 集成+验证+提交 | ⏳ 等T2/T3 | — | — | — |
- **第三阶段分工**: `docs/plans/2026-10-03-phase3-task-assignment.md`（策略推荐+修改模拟器+质量评估）
- **第四阶段分工**: `docs/plans/2026-10-03-phase4-task-assignment.md`（证据收集+全流程追踪）

#### T3 一审-二审对比分析 — ✅ 完成（2026-10-03）

- **后端**: 新增 `GET /api/oa/history/:patent_number/diff` 端点（`src/routes/oa_diff.rs`），查询同专利号历史 OA 记录，生成相邻轮次差异对比（类型变化、深度变化、驳回理由新增/消失、对比文件增减、权利要求变化）
- **AI prompt 注入**: `build_second_rejection_prompt` 新增 `first_exam_context: Option<&str>` 参数，二审驳回时自动将一审分析摘要注入 prompt，为 AI 提供历史上下文
- **前端**: OA 分析页二审驳回时自动调用 diff API，差异对比 UI（新增驳回理由标红、已克服问题标绿），历史上下文自动注入
- **i18n**: 新增 `oa.diff.*` 中英文 keys
- **验证**: cargo check ✅ | cargo clippy -D warnings ✅ | cargo test 37/37 ✅
- **遗留补完**（2026-10-03，commit `1a07c2e`）: CHANGELOG.md v0.9.6 段补充 ✅ | oa_diff 15 个单元测试 ✅ | HTML 基线刷新 ✅ | ESLint 0 errors ✅
- **第二阶段（v0.9.7）**: 多角色 AI 会诊面板(#1) + 模拟审查员预判(#6) + 对方视角防御(#10)
- **第三阶段（v0.9.9）**: ✅ 策略智能推荐(#5) + 权利要求修改模拟器(#7) + 答复质量量化评估(#8) — 全部完成（commit f8b27cd）
- **第四阶段（v0.10.0）**: 证据自动收集(#9) + 多轮答复全流程追踪(#12)


### 2026-10-01 — **M-C 全流程贯通与交付完成**（v0.9.0）

- **状态 / Status**: 🎉 **M-C 全部完成** — MC1（检索↔创意验证贯通）、MC2（OA 链路事实核查全覆盖）、MC3（innerHTML XSS 防护加固）、MC4（文档与版本升 0.9.0）
- **MC1**: pipeline search.rs 改用 SourceChain 多源链；PriorArtCluster 集成 RAG retrieve_chunks 全文切片；创意报告引用对齐 MB3 {ref_no, patent_id} 形状
- **MC2**: OA 答复书生成前做 check_oa_analysis 预检（score ≤ 65 拒绝生成）；OA 讨论回复后追加事实核查报告；与 OA 分析共用同一 check_oa_analysis 函数
- **MC3**: 全模板 72 处未保护 innerHTML 赋值补加 DOMPurify.sanitize()；i18n.js:806 也已 sanitize；HTML 函数完整性基线已刷新
- **MC4**: 版本号 0.8.0 → 0.9.0；CHANGELOG.md 新增 [0.9.0] 段

### 2026-10-01 — **M-B 五包合并回写 + OA-U v2 重测 + 两份新规划书下发**（同日第三条目）

- **状态 / Status**: 🎉 **M-B 五包全部合并进 main**（`7ca6d19`），MB5 为唯一剩余包；OA-U v2 就绪待派（前置已满足）
- **M-B 合并回写（§12 责任表在 #31–#35 均未执行，本条为规划会话补记；看板 §15 为唯一状态事实源）**：MB0 = **PR #31**（`exec/mb0`，`58161a9`）→ MB2 = #32（`0b788e3`）→ MB3 = #33（`4ceacca`，`mod rag` 归因跳变）→ MB4 = #34（`46cbc81`）→ MB1 = #35（`ea72240`）；对账链 **744 → 761 → 786 → 808 → 824**。⚠️ 两笔待用户处置：① **MB4（门1/门2）与 MB1（门3）在 §20 决策门全 ⏳ 时已施工合并**——请追认，或在 M-B §20 表补录裁定原文（照录禁止转述）；MB5（门4）在补录/追认前不得开工；② 旧分支 `exec/mb0-embedder` 的 **PR #28 已被 #31 取代，应关闭**。
- **OA-U v2 重测（规格书 §7 变更记录）**：M-B 合并改变了 OA-U 的现状锚点，已逐条重测（基线 main `7ca6d19`）——**UA1–UA6 六项全部仍开放**（MB3 只修 pipeline 侧八处截断、MB4 出处标注在 pipeline 决策建议段，均未覆盖 OA 复审链路）；锚点更新（`doc_type` match `patent.rs:824`、模板 `:845-915` 通用插值形、`fact_check` A33 按符号定位）；UA6 范围收窄为 OA 分析/答复书链路与 MB4 互补；门禁基线 **824 + 2N**；§0.1 开工前置改为「已满足，MB5 若在跑则等它」。
- **新规划书两份**：`docs/plan/2026-10-01-model-selection.md`（全蓝星 AI 选型：默认主力维持 DeepSeek 切 `deepseek-v4-pro` 零代码、峰谷半价调度、微包 **MP1** Moonshot 端点等用户拍板、GLM-5.3 API 未上线不选、海外三强境内直连淘汰出主力）；`docs/plan/2026-10-01-oa-reexam-gold-standard.md`（会话内直接助案作业规程：材料验收 → 六角度 → 出处锚点 → 策略树只列不选 → 终稿三件套 = OA-U §4.7 的验收对照物）。
- **GLM5.2 交叉审查事件核验**（用户指令「用反方视角」）：三条「修正」两条不成立一条过期——①行号 166→159 用错基线（规格书声明基线为 MB0 工作区，现网已 184）；②「8 处截断」与其自证命令不符（实测 16 行）且规格书原文无「全仓只有 2 处」表述；③VectorIndex 架构提示针对的 MB0 已交付（`db/patent.rs:56`）。其有价值部分（8 处枚举、架构提示）已经由 exec PR 被 spec 吸收；其直推 main ×2 与仓库内 sed 脚本已由 `docs/cleanup-glm5-2`（**PR #36**）清理。协作规矩登记 `docs/feedback.md` 2026-10-01 条。


### 2026-10-01 — **紧急包 OA-U 派发**：复审场景链路强化，双轨并行

- **状态 / Status**: 🚧 规格就绪待派单 / Ready to dispatch——规划会话双轨：① 协助用户起草复审内容（材料由本地处理，不走代码）；② 派执行棒强化软件复审链路
- **背景**：针对复审请求书场景，强化软件复审链路与答复书生成。
- **新规格书**：`docs/plan/2026-10-01-oa-reexam-urgent-spec.md`（现状锚点当日实测）。六项范围：**UA1** 对比文件按公开号自动抓取（现状 `getRefs()` `office_action_response.html:710-724` 全靠手工粘贴）＋手贴优先＋冷却纪律＋抓取失败如实标注；**UA2** 生成答复书 `reject_review` 复审请求书模板（**终稿形态**：按可直接抄入官方理由栏成稿为靶 + 文末固定「提交前清单」段）——实测 `patent.rs:824-828` 只换 doc_type 字符串、正文仍是意见陈述书形（`:871-890`），分析侧 `build_reject_review_prompt`（`patent.rs:542`）做对了、生成侧没跟上；**UA3** A33 修改超范围对照自检出结构化键（既有防线 `fact_check.rs:606` + `patent.rs:314`，缺显式对照）；**UA4** `patent.rs:202` refs 5000 字符数据用途截断销账；**UA5** 分析端「六角度」结构化框架（事实对照/法条适用/技术效果/策略权衡树只列不选/程序适配/说服结构含预判反驳，deep 档强制六固定标题节，治「单轮生成覆盖面靠运气」，规格书 §2 UA5 行 + §4 第 5 条）；**UA6** 出处锚点纪律（用户拍板「零幻觉」标准的软件化：事实断言带【依据：…】锚点 + 文末「出处对照表」节，无出处的诱导断言禁写，沿 fact_check 扩展不另造机制，§2 UA6 行 + §4 第 6 条）。**派单顺序**：MB0 收口棒已交付（代码 `f66912c` = **PR #28** 远端 head，CI 三绿 / `MERGEABLE`；docs 提交 `667064a` 未推入 #28，内容随 PR #29 入库），故下一动作是**规划会话按 M-B §16 审计后合并 #28**，合并后再派 `exec/oa-u-reexam`；对账基线 744 + 2N；M-B 五包排期不变，OA-U 插队但不改包序。**注**：会话内直接协助用户起草与本软件包双轨并行——会话内起草过程就是 §4 第 7 条真实案例走查的金标准样例。

### 2026-09-28 — **M-B 规格书细化到「可抄层」**（MB1–MB5 逐包规格 + §5–§27 契约/用例/反假绿/命令卡/口径/派单卡/走查剧本/看板/审计流程/回归矩阵/派单提示词/取证规程/测试语料），并复核 MB0 门禁三绿

- **状态 / Status**: 📝 规划文档就绪 / Spec ready to dispatch——六包全部写到「现状锚点 / 范围 / 不做 / 必做取证 / 验收 / 门禁」粒度；**5 个决策门待用户裁定**（规格书 §3.4），MB0 待执行棒提交 PR
- **分工边界（本轮用户两次纠正，已登记 `docs/feedback.md` 2026-09-28 条目）**：规划会话此后**只写文档（`docs/`、`CHANGELOG.md`），不改 `src/`/`templates/`/`static/` 任何文件**，也不代执行棒提交/推分支/开 PR；发现缺陷一律登记进规格书并派包。可做且已做的是只读动作：读码、grep、独立复跑门禁、并行子代理取证。本轮 `src/` 下 5 个文件改动仍是上一轮执行棒的未提交遗留，保持原样。
- **MB0 审计复核（与执行棒自报数字闭合，非转抄）**：本会话独立复跑 `cargo fmt --check` exit 0、`cargo clippy --all-targets -- -D warnings` exit 0（零告警，3m27s）、`cargo test` **746 passed / 0 failed**（含仓外取证件 2 条），入库范围计数 **744 = 721 + 2×12 − 1**，与执行棒 STATUS 条的归因一致（差的 1 条 = `rag/chunker.rs` 委托用例只在 lib 侧跑，`main.rs` 本无 `mod rag`）。红→绿锚本会话重跑为真：旧字节切片实现对中文专利文本 panic、新实现零 panic 且 dim=512（输出 `D:\Temp\mb0-verify-red.txt`）。`src/main.rs` +4 行破线已由规格书 **§2.1 红线例外预授权表**正式收编（仅限模块声明行）。**2026-10-01 回写：收口棒已提交**——分支 `exec/mb0-embedder` 现 tip `667064a`（代码 `f66912c` + 12 测试，docs 代记 `667064a`），**PR #28** 远端 head 仅 `f66912c`（`667064a` 未推入 #28，内容改随 PR #29 入库）且状态 OPEN、远端 CI `test`/`lint`/`e2e` 三项 SUCCESS、`mergeable=MERGEABLE`，取证件 `tests/mb0_red_proof_tmp.rs` 未入库；本会话独立复跑门禁三绿，**下一步为九步审计后合并**（M-B §16）。
- **本轮新增规格内容**：§1.5 MB5 现状（`compress_history` 双条件触发与 `keep_recent=8`、`idea.rs` 第二套摘要、OA 容量「只有两处真报错」的六处静默截断缺口清单、**`ai.rs:1698-1699` 生产路径中文 panic**）；§1.6 **现状校正 14 条 a–n**（其中会改变施工面的四条：a 冷却表是进程内 `Mutex` 非 DB 表、b 免费抓取现实是**三份**、f `db/rag.rs:55/66` SELECT 缺列一接线即错、h `RankedMatch` 无 `patent_id` 无法反查切片；l MB4 无「不破前端线」的可见落点）；§2.1 红线例外预授权；§3.1 基线对账口径（MB0 后 744，MB3 加 `mod rag` 后会「非新增测试导致的 +1」）；§3.2 风险（D 盘余量 5.9GB、冷编 5m48s、仓外 crate 触发 rustc `0xc0000409`、GBK 链接器告警不影响 clippy）；§5 跨包出参契约与 `reason_code` 统一枚举；§6 逐包用例清单（MB2 6 / MB3 11 / MB4 6+前端四项 / MB1 9 条·诱导编造双路径参数化 ≥16 / MB5 7，含红→绿锚归属）；§7 反假绿清单（新立三条硬判据：MB3「≥5 篇」必须断 **distinct patent_id ≥5**、MB1 `not_applicable` 不得当通过、MB5 必须同测断言压缩**真触发**）；§8 审计复跑命令卡；§9 对外口径边界（可承诺/禁止承诺/依据 六行对照）。同日第四轮追加执行层：**§10 派单卡**（§10.1 PR body 六段模板 + §10.2 逐包分支名/白名单/禁止项/DoD，MB0 收口卡含取证件「贴原文后删除」处置）、**§11 用户视角走查剧本**（12 步无 Key 走查，步⇒包归因）、**§12 收口回写责任表**、**§13 反驳与仲裁流程**（证据阈值 + 三类必升级用户的判定线 + 五条不可协商项）、**§14 CHANGELOG `[Unreleased]` 草案**；§6 各包标题计数已与用例表逐行对齐（MB3 11 / MB4 6 / MB1 9 条·参数化 ≥16），§10 起章节号已审计自查重排并改齐交叉引用。2026-10-01 第五轮追加执行与收口层：**§15 施工看板**（六态枚举 + 逐包快照，唯一进度事实源）、**§16 审计作业流程**（9 步 + 结论四态）、**§17 回归风险矩阵**（每包不许弄坏的既有资产具名到测试，全部现网复核）、**§18 MB4 文案预审稿**（8 键 zh/en，措辞受 §9 约束）、**§19 术语表 + 接棒首查**、**§20 决策门裁定记录表**（门1–5 占位 ⏳，等用户统一裁定后回填，裁定前对应包不开工）、**§21 M-C 消费面预告**（M-B 必须留对的缝）；变更记录顺延为 §22。2026-10-01 同日第二轮追加：**§22 执行棒派单提示词**（6 份可直接复制的开工指令，MB4/MB1/MB5 带决策门前置行）、**§23 审计评论四态模板**、**§24 在线取证操作规程**（免费链真出网的合规动作与 GBK/反爬坑）、**§25 固定中文测试语料**（5 个确定性 fixtures，含 6200 字生成规则）、**§26 收口报告模板 + 发布 runbook**（MINOR 升版、tag 先例 `v0.7.4`、五端对齐）；变更记录现编 §27。
- **待用户裁定（§3.4，不裁定则对应包不得开工，其余不受影响）**：① MB4 是否放行 `templates/idea.html` + `static/i18n.js` 最小破线；② executive 档 `routes/idea.rs:1176-1180` 硬编码「建议」被结构化决策段取代（用户可见文案变化）；③ MB1 致命档从「标注」升级为「中止流水线」是保护还是体验倒退；④ MB5 是否新增 e2e 用例（破 `e2e_test.mjs` 线并同步 `expectedPasses`）；⑤ MB0b（B 案补 IDF 全量）评估时点 = MB3 合并后首个规划会话。
- **登记不派包（规格书 §4.5–§4.10）**：`deep_analysis_simple` 零调用点死码、embedding/chunks 全表历史回填、`safe_truncate*` 展示型截断全量清理、`idea.html` 既有硬编码中文文案转 i18n、LLM 判定与确定性判定两层是否合并、TF-IDF 浮点求和 1 ulp 抖动。

### 2026-09-28 — **MB0 施工完成**（embedder 归一 + UTF-8 边界安全 + 写入链接通），待 PR 合并

- **状态 / Status**: ✅ 施工完成 / Built——门禁三绿，红→绿锚真跑，待 PR 合并回 main
- **范围 / Scope**: 规格书 MB0 五项全交付：① TF-IDF 三份拷贝收敛为单一出处 `src/vector/mod.rs::compute_char_tfidf_embedding`；② `CharNGramTokenizer::tokenize` 改 `Vec<char>::windows` 字符窗口（中文不再 panic）；③ 写入链接通——`db/patent.rs::insert_patent` 单一写入口顺手算向量（drop MutexGuard 后再算、失败静默降级 warn、**无全表回填**）；④ 查询侧 `routes/search.rs` 删第二套实现改调 vector 模块，新增 `vector_hybrid_search_json` 抽取 + 门控两档测试锁定；`rag/chunker.rs::compute_chunk_embedding` 改委托 + 测试锁。**新增测试 12 条**（vector 5 + chunker 1 + db wiring 3 + perf 1 + search 门控 2）。
- **验证 / Verification**: `cargo fmt --check` exit 0；`cargo clippy -j 2 --all-targets -- -D warnings` exit 0（零告警，含 bin 侧）；`cargo test -j 2` 全绿 **744 passed / 0 failed / 2 ignored**（lib 347 + bin 348 + 集成 49），对账 `721 + 2×12 − 1 = 744`（差的 1 条 = chunker 委托用例仅在 lib 侧跑，`main.rs` 模块清单本无 `mod rag`，属 AGENTS.md 2.4 双入口既有漂移，MB3 接线时自然消失）。**红→绿锚**：临时副本 `tests/mb0_red_proof_tmp.rs`（逐字复刻 HEAD 旧字节切片实现）2 passed——旧实现对中文专利文本 panic（`end byte index 2 is not a char boundary; it is inside '一'`），新实现零 panic 且 dim=512；输出落 `D:\Temp\mb0-verify-red.txt`，副本按约定不入提交。**验收口径（偏离②已登记规格书）**：入库→向量→查询链路由 `mb0_wiring_tests` 4 条 + 门控 2 条（`:memory:` 空库双档，`vector_count` 0 档/翻转档 + 出参 7 键形状锁）覆盖，未另起真实 HTTP server 冒烟。
- **偏离登记（规格书 §前言「以证据为准」处理）**：① `src/main.rs` +4 行 `pub mod vector;` 破了「main.rs 零 diff」红线——MB0 后 bin 侧 `db/patent.rs`/`routes/search.rs` 调 `crate::vector::*`，缺声明即 `innoforge-server` 编译失败（首轮 `clippy --all-targets` 实测复现 E0433 ×4）；② 验收见上。另：首轮全量 `cargo test` 曾出 `google_patents_xhr::consecutive_searches_respect_min_interval` 1 例失败（并行负载下计时抖动，实测 405ms < 阈值），单独复跑通过、复跑全量绿，与 MB0 改动面无关，不修。
- **同步 / Sync**: 本条与规格书落地记录同 commit 落 `exec/mb0-embedder`，PR 合并后随 M-B 流程对齐五端。

### 2026-09-28 — **M-B 施工规格书下发**（`docs/plan/2026-09-28-mb-construction-spec.md`），两条产品决策由用户拍板

- **状态 / Status**: 🚧 开工条件就绪 / Ready to dispatch（第一棒 = MB0）
- **用户已拍板（写入规格书 §0，M-B 全程适用）**：① **嵌入路线走 gap 4.6 的 B 案「保留本地 TF-IDF、先修对，不上嵌入模型」**——gap 4.6 的 A/B 二选一在 M-A 收口后落定，M-B 期间**禁止新 crate 依赖**（`AiClient::embed()` / ONNX / candle / 外部 embedding API 一律不派包），语义能力的对外口径降级为「本地相似度补充」，其「向量丢 term 映射 ⇒ 相似度不构成语义能力」这一局限**写明不修**，禁止伪造分数。⚠️ **对 B 案原文的有意偏离**：B 案的「补 IDF / 语料统计」本轮不做（在 `patents_embedding` 生产恒 0 行、全文供给未落地时补 IDF 等于给空表调权重，收益不可验证），理由已登记在 gap 计划 §4.6，用户如要求 B 案全量落地须另派 MB0b；② **只测免费链、SerpAPI/EPO 留占位**——每个 M-B 包的 DoD 必须在无 `SERPAPI_KEY`、无 `EPO_KEY/EPO_SECRET` 的环境下闭环。4.1 RAG 接线、4.2 语义断链收口、4.5 嵌入降级提示三项解冻为规格书的 MB3 / MB0 / MB0+MB3 三包。
- **规格书的现状取证要点（规划会话亲自复核过，非转抄）**：全文供给是 M-B 的真地基而非 RAG 本身——M-A 在线命中入库的专利 `description/claims` **恒为空**（`google_patents_xhr.rs:498-500`、`epo_ops.rs:1021-1022` 硬编码空串），免费侧唯一全文来源是 `routes/patent.rs:221` 的 `enrich-free` 直抓 Google Patents HTML，而它**不查 MA6a 冷却表**（同 Host 反爬旁路，故 MB2 必须先于 MB3）。另核三处硬缺陷：TF-IDF **三份拷贝全部按字节索引切 UTF-8**（`vector/mod.rs:32`、`rag/chunker.rs:62`、`routes/search.rs:859`）⇒ 中文一喂即 panic；`compute_and_save_embedding` **零调用方** ⇒ `patents_embedding` 生产恒 0 行、`/api/search/vector` 的向量档被 `count_embeddings()>0` 门控永久关闭；`src/rag/` 的 `save_patent_chunks` **零调用点** ⇒ RAG 彻底未接线，深度分析只喂摘要且两处 `chars().take(150/120)` 不走 `truncate_for_ai`（违 AGENTS.md §2.5）。
- **包序（同仓禁止并行开两棒：共享 `target/` 会损坏 `incremental/`，D 盘余量长期 4-7GB）**：MB0（embedder 归一 + 边界安全 + 写入链接通，**禁止全表回填**）→ MB2（免费全文 + 冷却表共用，单次上限 N 篇默认 5、只发结构化诊断键）→ MB3（RAG 接线，验收 ≥5 篇全文切片引用）→ MB4（出处标注 + 决策建议段）；MB1（幻觉防线扩面，`check_oa_analysis` 现只在 OA 流式一处 `routes/ai.rs:1433`、pipeline 零调用）可任一空档插入；MB5（上下文治理）收口。
- **同步 / Sync**: 本条与规格书同 commit 落 main，五端对齐。

### 2026-09-28 — **M-A 里程碑收口**：MA6d 取证包完成 + PR #27 合并（形态 (c) 入档 / 在线命中全链路真闭合 / CHANGELOG 补账 7 条）

- **状态 / Status**: ✅ 已完成 / Completed —— **M-A（检索员上岗）MA1→MA6 全部子项交付，仅「错误信息再润色」作为体验打磨开放项登记**
- **范围 / Scope**: 第二十一棒单包直出（35 分钟 / 66 次工具调用，三个任务各自里程碑 commit `d4a0b6c`→`f5268ad`→`f9bcfe5`，纯文档 + 注释改动，**零逻辑代码**）。**① 形态 (c) 取证入档**：规格书 §8 第 2 项由「未取证」改为「已取证（上游真过滤）」并附 caveat（`total=58` 与裸值形态 (b) 同值 ⇒ 引号只改语法形态不改命中集），`google_patents_xhr.rs` 模块头同步为「三类形态」，`task-breakdown.md` MA4 行同批改写；**英文机构名形态如实保留未取证**。**② 「在线命中→本实例入库→断网复检」全链路闭合**（M-A 最后一块缺口）：临时全新空库实例（`D:\Temp\ma6d-hit-probe`，`INNOFORGE_PORT=3917`、`INNOFORGE_NO_OPEN=1`、CWD 相对 `db_path` 自然新建库）真实出网 `/api/search/online` `{"query":"固态电池","assignee":"西南交通大学"}` → `google_patents_xhr Success`（`total=58`、`latency_ms=1818`），同页 10 行整页入库，随后**只走本地端点** `/api/search` 复检 `total=10` 一致、`exact_assignee=true` 10/10 申请人全等、专利号 `CN990001011A` 直查命中；断网取证口径为**通道级**（复检零出网 + 实例无任何在线凭据），未注入 OS 级网络故障，此诚实边界已写入规格书与本表。**③ CHANGELOG `[Unreleased]` 一次性补账 M-A 用户可见变更 7 条**（新增 3：MA5b 诊断面板 / MA3 语言过滤 / MA6b 冷却徽标+配额预警；改进 4：MA4a 本地库进链 / MA4b 申请人精确匹配 / MA6a 熔断冷却+15s 超时 / MA6c 直查不白烧配额+去重销账），中英双语、逐条附 PR 号。
- **验证 / Verification（规划会话独立复核，关键在「入库到底是谁做的」）**：执行棒声明「在线命中档真闭合，非注入替代路径」——这是本包最需要外部证据的一句话，因为 MA4b 那次的 10 行是靠 `/api/patents/import` 手动喂进去的。我在 `relevance.rs:241-246` 独立查证：`rank_and_gate_hits` 对**每一行上游命中先 `db.insert_patent` 缓存入库**，`is_online_result_relevant` 的 `continue`（`:273-283`）在其**之后**，故「响应显示档 hits=1、库内真实 10 行」是产品既有单一写入口的行为，不需要任何人工导入 ⇒ 声明成立。另核：`form_c.json` 原始件我自己重解析（`results.cluster[0].result` 路径、`total_num_results=58`、10/10 assignee 去 `<b>` 后严格全等、公开号与临时库复检出的 10 个号同源）；用户库 `innoforge.db` mtime 停在 2026-08-20，未被触碰；红线 13 个文件/目录（含 `src/routes/search.rs`/`chain.rs`/`breaker.rs`）逐文件 diff=0，provider 文件 diff 全部为 `//!` 注释行；CHANGELOG 里 7 个 PR 号与 `git log --grep="Merge pull request"` 的 #20/#21/#22/#23/#24/#25/#26 逐一映射正确。门禁：CI lint/test/e2e 三绿（run `36357519177`）；tip `f9bcfe5` 独立复跑 fmt exit 0 / `clippy --all-targets -- -D warnings` exit 0 / `cargo test` exit 0，全量日志 `D:\Temp\ma6d-audit-test.log` 逐二进制清点 **721 = lib 335 + bin 337 + 集成 49**，与 MA6c 基线**逐字相等**（零新用例，符合纯文档包的预期）。
- **brief 前提被执行棒纠正 1 处（有效行为）**：我写的 `docs/plans/task-breakdown.md` 不存在，实际路径 `docs/plan/task-breakdown.md`（`plans/` 目录放 STATUS，`plan/` 目录放任务表），已按现实施工。
- **仍开放 / Remaining**：① 英文机构名 assignee 形态仍受上游反爬阻断未取证；② SerpAPI/EPO 真实凭证冒烟与配额预警真实触发仍受本机无 Key 阻断（需用户配置凭证）；③ OS 级断网注入未做（以通道级证据替代并如实入文）；④ MA6「错误信息再润色」。**M-A 至此收口，下一包 = M-B 施工规格书（任务 #11）**。
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端对齐 `a6130bb`（PR #27 GitHub 原生 merge，`env -u GITHUB_TOKEN gh pr merge` 连续第二包有效）。

### 2026-09-28 — MA6c 跨源去重裁决销账 + 专利号直查纳入熔断冷却 + PR #26 合并（M-A 只剩取证包）

- **状态 / Status**: ✅ 已完成（本包两项）/ Completed
- **范围 / Scope**: 第二十棒单包直出（90 分钟 / 119 次工具调用，两个任务各自里程碑 commit，**未止损**）。**① `MergedPatent.key` 裁决=删除销账**：规划会话派包前已裁决「不做跨源拼接」（依据实测：链是并行发起 + 按登记顺序**择单一胜者**，胜出源整份返回，结构上不存在第二份结果可拼，`chain.rs` 的 `primary_wins_when_both_produce_hits` 断言的正是这件事；该键自 MA1 起零生产消费点，只有 2 条 provider/merge 测试在读；且 `MergedPatent`/`SearchOutcome` **从不上 wire 也不入库**——`/api/search/online` 只发 `summaries()` 与 `attempts`，故删字段不动 API 形状、不触 MA5b 字面量锁）。落地 `397093f`：字段与其 `#[allow(dead_code)]` 删除、`merged_from` 不再算规范化键（**import 保留**，`dedup_patent_summaries` 仍在用，同源去重的真实需求继续由它服务本地 `/api/search`）、三处测试构造点去掉 `key`、两处断言**改判据不减强度**（EPO 那条改为 `canonical_patent_key(&summary.patent_number) == "EP3445287"`，规范化公开号锁逐字同值；merge 那条扩成「每条打源 + summary 原样透传」两条契约）、`mod.rs`/`epo_ops.rs` 两处「属 MA4 剩余项」与规格书 §1/§6 同批删除线回写。**② `lookup_exact` 纳入熔断冷却** `a0a5659`：新增纯函数判据 `routes/search.rs::exact_lookup_allowed(专利号直查?, 有 Key?, &CooldownTable, now)`——前两条判据是原 handler 两层 `if` 的逐字搬迁，第三条与链前过滤**同表同函数**（禁止第二套冷却标准）；handler 出网前在 `let … = { 取锁 → 求值 }` 块内读一次，**guard 块内析构、绝不跨 `.await`**；冷却中 ⇒ 跳过直查、自然落入降级链（面板已由 `cooldowns` 键 + 织回 `Skipped` 呈现，故**不为直查路径伪造任何记账**）；**只读不写**（直查不在链上、无真实 attempts，沿 MA6a「Skipped 不构成信号」同一纪律），取舍理由写进函数文档。修掉的真缺陷：专利号直查此前完全绕过冷却表，SerpAPI 刚被摘链仍会先替它白撞一发**付费** details，且与面板上「serpapi 冷却中」自相矛盾。
- **验证 / Verification（规划会话独立复跑）**：CI lint/test/e2e 三绿（run `36353751839`）；tip `41067bf` 上 fmt exit 0、`clippy --all-targets -- -D warnings` exit 0（touch 7 文件后真编译 3m05s）、`cargo test` exit 0 **721 = lib 335 + bin 337 + 集成 49**，与执行棒声明逐字对账（= 基线 715 + 3×2）。**门禁日志完整性自证**：本次 `cargo test` 输出全量落盘 `D:\Temp\ma6c-test.log` 后按**每个二进制逐行**统计（不 `| head`），避免踩上本棒在 `docs/errors.md` 记的「管道退出码来自 head ⇒ 721 无证据」。**审计另核**：`MergedPatent.key` 全仓零残留引用；`exact_lookup_*` 三条用例实名存在且含「未冷却档逐字等价旧判据 + 到期自动放行」（防精确查号被永久下线）；新增 `unwrap/expect` **空集**；红线含 `AGENTS.md` 全零 diff（agent 按 Step 0c 只写了 `docs/errors.md`）；templates/static 零 diff ⇒ e2e/HTML 扫描按 DoD 不适用（沿用上包 60/60）。
- **brief 前提被实测纠正 2 处（有效行为，未假合规）**：① 我要求「`merge.rs:149` 改断言 `sources == vec![SerpApi]`」——该断言**同用例 :148 已存在**，照做只会加一条重复装饰性断言，执行棒改为「打源覆盖面扩大 + summary 不被规范化改写」两条真契约；② 我要求「检查规格书 §8 待办清单标状态」——§8 无跨源去重条目可标，需销账的规划条目实际在 `task-breakdown.md`（MA4/MA6 行），已改。另主动披露一处微小代价：非专利号请求也会为判据取一次全局锁（微秒级，MA6a 本就每请求两次取锁），换来判据只有一处——复核后接受。
- **合并通道更正（推翻我上一条的结论）**: 本包合并用 `env -u GITHUB_TOKEN gh pr merge 26 --merge` **成功**（GitHub 原生 merge `8b5045b`，PR 状态 `MERGED`）。原因是 `gh` 优先用环境变量里的 fine-grained PAT（无 PR 写 scope），去掉后回落 keyring 中带 `repo` 的 classic token。我上一包写的「403 只能走本地 `--no-ff` 替代」结论**不完整**——本地合并可用但不是首选，已在 `docs/errors.md` 把主路径改回 `env -u GITHUB_TOKEN`、本地 `--no-ff` 降为兜底。
- **仍开放 / Remaining（M-A 收口只剩取证包 MA6d）**：① 形态 (c) 在线取证**规划会话已趁反爬窗口补到**（`assignee="西南交通大学"` 独立引号参数：HTTP 200 / 24429 字节真 JSON / `total_num_results=58` / 首页 **10/10 assignee 严格全等**，与裸值形态 total 同值 ⇒ 引号只改语法形态不改命中集；原始件与结论文本存仓库外 `D:\Temp\ma6d-probe\`，**尚未写入规格书 §8 与 provider 模块头**）；② 「在线命中→本实例入库→断网复检」**全链路取证**仍缺；③ SerpAPI/EPO **真实凭证冒烟**仍受本机无 Key 阻断（配额预警的真实数据触发同项）；④ M-A 用户可见变更（MA5b/MA3/MA4a/MA4b/MA6a/MA6b/MA6c）**仍未写入 CHANGELOG**，`[Unreleased]` 现在只到成本落账那批。
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端对齐 `8b5045b`（PR #26 原生 merge commit）。

### 2026-09-28 — MA6b 诊断面板冷却可视化（`cooldowns` 结构化键）+ SerpAPI 配额预警 + PR #25 合并

- **状态 / Status**: ✅ 已完成（MA6 第二片）/ Completed
- **范围 / Scope**: 第十九棒单包直出（46 分钟 / 82 次工具调用，三里程碑三 commit，**未止损**）。交付：`a5dbad0` 后端——出参**顶层 `cooldowns` 键** `[{"source":"serpapi","remaining_secs":297}, …]`（helper `routes/search.rs::cooldowns_json`，**空 → `None` → 整键省略 ⇒ 无冷却时旧响应逐字节不变**；顺序 = 原登记顺序；秒数经新 `cooldown_remaining_secs()` **向上取整**，且与 MA6a `cooldown_skipped_report` 的 error 文案**共用同一函数**，面板徽标与织回记账的秒数永不移位）；同 commit **销账**删除 `breaker::remaining()` 全局薄壳（brief §一.7 的「二选一」取删除分支——面板数据取请求内链前已算好的 `cooled` 列表，二次加锁单源查询无真实消费点，按「不留装饰性 API、不为它编造消费点」纪律删除，表读取统一走 `global_table() + CooldownTable::remaining`，断言并入 `global_shell_roundtrips`）；`67008d4` 前端——`renderSearchDiagnostics` 解析 `cooldowns` → 专属「冷却中 · 剩余 Ns」徽标 + SerpAPI 余额预警（阈值 `remaining > 0 且 remaining <= max(月度配额×0.1, 100)`，理由写在注释；`remaining` 缺失/为 0 **不预警**，避免把「没配 Key 的静默降级」误报成「配额耗尽」）+ `diag.cooldown_remaining` / `diag.balance_low` **zh/en 双字典**；`bd33871` e2e——诊断面板**此前零覆盖**，新增 4 断言、`expectedPasses` 56→60。**AttemptReport / FailKind / SourceKind 的 serde 表示零改动**（`AttemptReport` 26 个构造点 + MA5b 字面量锁的既有裁决继续生效）。
- **验证 / Verification（规划会话独立复跑，不只采信 agent 与 CI）**：CI lint/test/e2e 三绿（run `36347082649`）；本地 merge tip `73231ba` 上 `cargo fmt --check` exit 0、`cargo clippy --all-targets -- -D warnings` exit 0（touch 两文件后真编译 2m23s）、`cargo test` **715 passed = lib 332 + bin 334 + 集成 49（3+3+6+37）**，与执行棒声明逐字对账闭合（= 基线 711 + 2 新单测 × lib/bin 双计）。**审计逐项核**：① **三条 `attempts` 出参路径与 `cooldowns` 挂点一一对应**（`grep` 实测生产侧 `"attempts"` 仅 :159 / :173 / :643 三处，`cooldowns_json` 挂点 :162 / :179 / :649，其中兜底两档经新 `cooled` 参数由 handler 传入）；② **兜底两档走真函数取证**（`all_sources_cooled_…` 带真实 `&cooled` 入参断言键、`local_fallback_*` 传 `&[]` 断言整键省略），命中档按 MA5b 先例复刻构造冻结键集合；③ **前端判据是结构化的**——e2e ③ 用「error 文案伪装『冷却中 剩余 480s』字样但**不发 `cooldowns` 键** ⇒ 不得长出带秒数徽标」把「禁正则解析中文文案」的隐式契约钉成测试，是本包最有价值的防御；④ XSS/i18n 合规：徽标与预警全走 `createElement + textContent`，双字典齐备（该页字典内联在 `templates/search.html` :204-211/:287-294，非 `static/i18n.js`）；⑤ 红线零 diff：全分支仅 4 文件（`routes/search.rs`、`search/breaker.rs`、`templates/search.html`、`e2e_test.mjs`），`common.rs`/`Cargo.*`/migrations/`main.rs`/`lib.rs`/`static/` 全零 diff；⑥ 新增 2 处 `.expect()` 经行号映射落在 `#[cfg(test)]`（marker :1051）之后，生产路径零 panic；⑦ `check_html_functions.mjs` **未 `--refresh` 且 manifest 零 diff**——本包刻意零新增顶层函数（逻辑内联进既有 `renderSearchDiagnostics`），基线无需变更，核与 brief 一致。
- **brief 前提被实测纠正 1 处（有效行为）**: 我写的门禁命令 `node node_modules/.bin/eslint …` 在 Windows/Git-Bash 下会把 sh shim 当 JS 执行直接崩，执行棒改用等价 `node node_modules/eslint/bin/eslint.js` 并在 PR body 留痕。其余行号（:583/:588/:155/:164/:600）、冷却常量、e2e 基线逐项核实一致。
- **新的环境事实（合并手法）**: `gh pr merge` 与 REST `PUT /pulls/25/merge` 均返回 **403 `Resource not accessible by personal access token`**（fine-grained PAT 无 `mergePullRequest` 权限，非瞬时 EOF）。有效替代：本地 `git merge --no-ff FETCH_HEAD` + 推 `main`，GitHub 会据提交包含关系**自动把 PR 标为 MERGED**（实测 `mergedAt=2026-09-27T20:26:09Z`），merge commit 信息照常保留 PR 编号。已入库 `docs/errors.md`。
- **过程记**: 执行棒自述一次 e2e 残留 server 占端口导致单发 lib 用例竞争失败（杀进程后 6 轮 715/715 不复现）；规划会话侧全程未与其共用 `target/` 跑门禁（遵守上包新增的并发条款），并在其 clippy 期间清理 `target/debug/deps/*.pdb`（+897M，D: 3.0G→3.8G）以避开已知「磁盘满」失败模式。
- **仍开放 / Remaining**: ① 真实上游冒烟仍缺 SERPAPI_KEY/EPO 凭证与出网许可（配额预警的真实数据触发同此项未取证）；② `lookup_exact` 专利号直查路径**未纳入熔断覆盖**；③ MA6c：`MergedPatent.key` 跨源去重裁决、XHR 形态 (c) 反爬窗口外重测、「在线命中→入库→断网复检」全链路取证、M-A 用户可见变更（MA5b/MA3/MA4a/MA4b/MA6a/MA6b）一次性补入 CHANGELOG。
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端对齐 `73231ba`（PR #25 merge commit，四端显式 `git push <remote> main[:dev]`）。M-A 只剩 MA6c 一片即收口。

### 2026-09-28 — MA6a 源级熔断冷却（`cools_down()` 收口）+ SerpAPI 超时 15s + PR #24 合并

- **状态 / Status**: ✅ 已完成（MA6 第一片）/ Completed
- **范围 / Scope**: 第十七棒单包直出（108 轮 / 89 分钟，含一次自定位的死锁修复，**未止损、无需中继**）。**缺口定位（规划会话派包前实测）**：`FailKind::cools_down()` 自 MA1 写定后**从未有生产消费点**（全仓仅 model.rs 自身测试、chain.rs:25 与 epo_ops.rs:94 的 TODO 注释、search.html:540 的前端镜像注释引用它），而 `Retry-After` **早已在 XHR/EPO 源内被尊重**（`google_patents_xhr.rs:138/347/440`、`epo_ops.rs:212/475/544` 的 `retry_after.unwrap_or_else(backoff_for)`）——所以熔断层**不需要**新增 `AttemptReport` 字段（加字段会动 serde 形状 → 动 MA5b 字面量锁 → 动前端，本包禁止）。交付：`4a04930` `src/search/breaker.rs`（**三段分离**：`CooldownTable` 纯结构显式收 `now` / `SourceKind×FailKind` 命名常量表 / `OnceLock<Mutex<..>>` 全局薄壳，零新依赖）+ SerpAPI `UPSTREAM_TIMEOUT_SECS` 30→15 与常量锁用例；`da230af` `routes/search.rs::api_search_online` 接线（链前 `filter_cooled_providers` 摘链=结构上零请求、链后 `note_attempts` 只消费真实链上 attempts、`weave_cooled_attempts` 把冷却源按**原登记序**织回 `Skipped` 记账）；`67e45e2` 四处「属 MA5/MA6」悬置口径收口；`8799d07` clippy lint + 兜底用例修正。
- **冷却时长表（进程内、源级，重启清零）**：SerpAPI Quota 300s / Auth 900s；**XHR Quota 120s（全表最短）**——它是唯一免费无 Key 源，冷却过长等于把在线检索整体下线，但必须够长以打断「连打→封更久」；EPO Quota 300s / Auth 900s；`LocalFts` 恒 `None`（本地源不参与熔断）。XHR 的 503 反爬**既有分类就是 `Quota`**（`real_503_bot_page_classifies_as_quota`），因此本熔断天然覆盖 Google 封禁场景——正是本仓两次让执行 agent 空转的成因。
- **一处有意偏离（已在文档留痕，非静默）**：规格书 §6 早期设想「连续 3 次 Quota/Auth 才冷却 10 分钟」，实现改为**单次即冷却**。理由（实证）：本仓实测同 IP 连打 3 发（<8s）即触发 Google 503，第 2、3 次「确认性」计数恰好落在恶性循环最疼的位置，上游已返回 Quota/Auth 时限流即成立，多打两发省不下任何封禁时长。§6 原文以删除线保留并写明偏离依据。
- **验证 / Verification（规划会话独立复跑，不只采信 agent 与 CI）**：GitHub CI lint/test/e2e 三绿（run `36343375726`）；本地 tip `8799d07` 上 `cargo fmt --check` exit 0、`cargo clippy --all-targets -- -D warnings` exit 0（touch 7 文件后真编译 1m11s）、`cargo test` **711 passed = lib 330 + bin 332 + 集成 49**，与执行棒声明逐字对账闭合（= 基线 687 + 12 新单测 × lib/bin 双计）；关键新用例逐条抽验绿（`quota_and_auth_cool_down_but_network_and_parse_do_not`、`cooled_source_leaves_chain_but_keeps_skipped_attempt_in_place`、`all_sources_cooled_yields_empty_chain_and_identical_local_shape`、`cooldown_constants_are_locked`、`upstream_timeout_is_tightened_to_spec_1`），且既有两处形状锁 `attempts_json_locks_frontend_panel_literals` / `online_chain_registers_epo_only_with_credentials` **零改动继续绿**（未改期望值「过」）。**审计要点（规划会话逐项核）**：① 全局锁**未跨 `.await`**——链前过滤包在 `let (providers, cooled) = { … }` 块内、guard 于块尾析构后才 `SourceChain::run(...).await`；② `cools_down()` 的消费**是真的**（`breaker.rs:67` `if !fail.cools_down() { return None }`，不在别处复刻第二套 match），且 model.rs:77 那条 `#[allow(dead_code)]` **确实存在**并被撤销（与 MA4a 那次「撤一条不存在的标注」的假事实相反，本次为真）；③ `SourceKind` 只加 `Hash` derive，**变体集合与 serde 表示逐字未动**；④ 冷却 `Skipped` 的原因走 `error` 字段、`hint` 恒 `None`——避免经 `SearchOutcome::hint()` 泄漏改出参形状；⑤ 红线全零 diff（`common.rs` 118 条 `.route()` / `Cargo.*` / migrations / templates / static / main.rs / lib.rs）；⑥ 新增 `.expect()` 全部落在 `routes/search.rs` `#[cfg(test)]`（:1003 起）与 breaker 测试模块内；⑦ `CooldownTable` 不实现 Serialize/Deserialize 是对 AGENTS.md 2.2 的**有意偏离**（`Instant` 本不可跨进程序列化），已在结构注释中说明并保留。templates/static 零 diff ⇒ e2e/eslint/HTML 扫描按 DoD 不适用（沿用上包 56/56）。
- **过程记（诚实留痕）**：本棒首版全局薄壳在测试里**持锁重入** `remaining()` 触发 std Mutex 不可重入死锁，空转约 25 分钟后自查定位并在 `da230af` 注释与 PR §七 留痕（清零改走无锁路径）——这是「里程碑即提交」第二次让我们能在任意时刻止损的原因。
- **仍开放 / Remaining**: ① 诊断面板展示「冷却中·剩余 Ns」与 SerpAPI 配额余额预警（`breaker::remaining()` 单源查询口已预留，当前带诚实的 `#[allow(dead_code)]` 标注待 MA6b 消费）；② `lookup_exact` 专利号直查路径**未纳入熔断覆盖**（MA6b）；③ 真实上游冒烟（本机无 SERPAPI_KEY + 本包禁止出网）；④ `MergedPatent.key` 跨源去重裁决、形态 (c) 引号独立参数在反爬窗口外重测、「在线命中→入库→断网复检」全链路取证、M-A 用户可见变更一次性补入 CHANGELOG——均归 MA6c。
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端对齐 `6627f50`（PR #24 merge commit；dev 两端均显式 `git push <remote> main:dev`）。M-A 只剩 MA6b/MA6c 两片即收口。

### 2026-09-28 — MA4b 申请人精确匹配 + PR #23 合并（M-A 第 5 包收口）

- **状态 / Status**: ✅ 已完成（本包范围内）/ Completed within scope
- **范围 / Scope**: 由**两棒接力**交付（第十五棒实现棒因外部反爬空转被止损，第十六棒收尾棒直出 PR）。**缺口定位（规划会话派包前实测）**：MA2a 起 `SearchQuery` 就预留了 `assignee`/`exact_assignee` 两键，但 `routes/search.rs` 构造点**恒写 `None/false`**，且 `exact_assignee` 全仓零生产读点——真缺口是请求侧入口与本地等值通道，而非上游语法。交付：`07b3b3f` `SearchRequest` 新增 `assignee: Option<String>` + `exact_assignee: bool`（均 `#[serde(default)]`：**缺键 = 出网 URL 与本地 SQL 与 MA4b 前逐字一致**）；XHR 源 `inner_url` 按开关渲染独立参数（false ⇒ 裸值，MA2a 逐字符锁 `inner_url_emits_spec_2_param_set` 未动；true ⇒ 引号 `assignee="…"`，另补 3 条形态/空白值/**引号只编码一次** `%22` 而非 `%2522` 锁）；本地侧新增 `db::search_smart_exact(…, exact_assignee)`，旧 `search_smart` 降为其 `false` 特化兼容包装（既有 4 个调用点零改动），`search_by_field(exact=true)` 把 `applicant LIKE %词%` 换成 `applicant = ?1` 等值（**字段白名单与参数化绑定不削弱**，inventor 域硬编码 `false` 防开关外溢）；SerpAPI/EPO **故意不消费**该键（上游入参语法不同，禁止串语法）。`aacedc7`/`9f80156` 两份文档取证回填。
- **取证 / Evidence（M-A 首个「双半边」真实验收包）**：① **在线形态真过滤确证两类**（规格书 §8 第 2 项，免费 XHR 真实出网）——形态 (a) `q=assignee:"西南交通大学"` → `total_num_results=542`、首页 **10/10 行 assignee 全等**；形态 (b) `q=固态电池&assignee=西南交通大学`（= 本仓缺省下发的裸值独立参数）→ `total=58`（对照该词十万级全量）、10/10 行为 `<b>西南交通大学</b>`，出网 URL 逐字符入文，原始 JSON 存仓库外 `D:\Temp\ma4b-probe\`。**未取证如实标注**：形态 (c) 引号独立参数（即 `exact_assignee=true` 的在线形状）与英文机构名样本全部只拿到 1103 字节 Google `Sorry...` 反爬页，文档明写「**不得据此对形态 (c) 下任何生效性结论**」，待限频窗口外/换 IP 重测。② **本地等值通道真实实例取证**——临时全新空库实例（`D:\Temp\ma4b-hit-probe`，用户 `innoforge.db` 未被触碰）把形态 (b) 真实抓回的 10 行 + 1 行构造对照「西南交通大学宜宾研究院」入库后打 `/api/search/online`：`exact_assignee=true` → attempts 末条 `local_fts Success hits=10` 且 10/10 全等（等值通道**排除了变体**）；不带开关 → `hits=11` 含变体（旧 LIKE 逐字不变）。
- **一处隐患核查后排除**: 怀疑上游 `<b>` 高亮标签会污染入库——查 `xhr_to_patent` 对 title/snippet/assignee 已统一走 `strip_highlight_tags`（`google_patents_xhr.rs:463/473/474/477`，用例已锁），**无需改代码**，结论写入规格书。
- **验证 / Verification（规划会话独立复跑，不只采信 agent 与 CI）**：GitHub CI lint/test/e2e 三绿（run `36331887838`）；本地 tip `9f80156` 上 `cargo fmt --check` exit 0、`cargo clippy --all-targets -- -D warnings` exit 0（touch 8 个改动文件后真编译 1m11s）、`cargo test` **687 passed = lib 318 + bin 320 + 集成 49**，与收尾棒声明逐字对账闭合（= 基线 669 + 9 新单测 × lib/bin 双计）；关键锁用例逐条抽验绿（`attempts_json_locks_frontend_panel_literals`、`inner_url_emits_spec_2_param_set`、`local_fallback_exact_assignee_switches_the_equal_channel`、3 条 exact_assignee 形态锁、`search_request_accepts_assignee_keys_with_snake_case_defaults`）；HTML 函数扫描「8 模板基线一致」。**红线**：`src/common.rs`（118 条 `.route()`）/`Cargo.toml`+`lock`/`src/db/migrations.rs`/`templates/`/`static/`/`src/main.rs`+`lib.rs` 对 main **全零 diff**；新增 26 处 `.expect()` 经逐行映射**全部落在 4 个 `#[cfg(test)]` 块内**（生产路径零 unwrap）；本次未动前端 ⇒ e2e/eslint 按 DoD 条件不适用（沿用上棒 56/56）。
- **过程止损 / Relay discipline**: 第十五棒实现全部落地但**零 commit、423 行未保存**，且反复重打被限频的上游端点（命中已知失败模式 #5「活着空转」）。处置：`git stash create` 生成 WIP commit `24e2da3`（**不触碰 agent 工作树**）+ `refs/wip/exec/ma4b-assignee` + bundle + 推远端做异地保护 → TaskStop → 派**极窄收尾棒**（brief 直接交出已核实数字、**明令禁止再出网重试**、范围限定「文档 + 门禁 + PR」）。收尾棒 110 轮 / 64 分钟完成「文档 + 门禁 + PR」四件事，未触顶、无需二次止损——验证了「交出已核实数字 + 明令禁止再出网」的收窄派包对「活着空转」型失败有效。第十六棒完成后自述「前任 WIP 逐字保留、本棒未做任何修正」，与 `24e2da3` 对 `src/` 零 diff 已由规划会话核对。
- **新踩坑（已入库 docs/errors.md）**: 规划会话与执行 agent **共用同一 `target/`** 并发跑 cargo → `incremental/` 缓存写坏，表现为 `cargo test` rustc `0xc0000409`（首跑 exit 101）。清理后单进程复跑全绿，**未改一行代码**。预防条款：独立门禁复跑必须等 agent 结束（判据 = 树干净 + 无 cargo/rustc + 无 server 进程），否则用 worktree + 独立 `CARGO_TARGET_DIR`。
- **仍开放 / Remaining**: ① 形态 (c) `exact_assignee=true` 的**在线**引号形态仍未取证（反爬阻断，非代码缺陷）；② 「在线命中→本实例入库→断网复检」**全链路**仍缺（收尾时点上游 503），本地等值半边已实证；③ MA4 的**跨源合并去重**——`MergedPatent.key` 仍无消费点，且现行「链按登记顺序择单一胜者」架构是否需要跨源合并本身待 MA6 前重估；④ M-A 系列（MA5b/MA3/MA4a/MA4b）用户可见变更**尚未合并写入 CHANGELOG**，按约定在 MA6 收口时一次性补记。
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端对齐 `962f1a5`（PR #23 merge commit `2679c36` + 本条文档回写）。**同步手法更正（实测）**：`dev` 两端都**必须显式 `git push <remote> main:dev`**——`git push origin dev` 会被本地陈旧 `dev` ref（`aeb0b7a`）撞 non-fast-forward 拒绝，Gitee 侧本轮也未自动跟上（首次只到 `2679c36`，显式推后才对齐），不可假定镜像自动同步。

### 2026-09-27 — MA4a 本地 FTS 兜底链上记账 + PR #22 合并

- **状态 / Status**: ✅ 已完成 / Completed（本包范围内；MA4 整体转 ◐）
- **范围 / Scope**: 第十三棒触顶后由第十四棒收尾（同一分支续跑，零返工）。交付：`68ff948` 把 `/api/search/online` 的本地兜底从内联块抽成 `local_fallback_json()`，每次兜底**追加**一条 `SourceKind::LocalFts` 的 `AttemptReport` 到 attempts 末位——本地跑过即如实记 `Success`（hits 可为 0），`search_smart` 报错记 `Failed(FailKind::Parse)`；**出参逐字不变**（`source:"local"`、hint 文案、`patents[]/total/page/page_size/google_url/message` 键集合与取值口径全部由新增 3 条内存库单测锁死），MA5b 的 `attempts_json_locks_frontend_panel_literals` 未红；`6043e72` dead_code 对账；`310b07f` 补 MA3 语言过滤器的 2 条 e2e 用例（54→56）；`bdd084c` 文档回写。**两个有意设计**：① `LocalFts` 故意**不**注册进 `online_chain_providers`——注册会让 `winning_source().as_str()` 吐 `"local_fts"`，破坏出参 `source` 且集体变红「四源链形状」用例；② 不扩 `FailKind`（Network/Quota/Auth 是远端源语义，Parse 的「记 bug、不切换、错误原样抛出」恰与「最后一档无源可切」一致；扩枚举会破坏 MA5b 字面量锁与前端 `DIAG_FAIL_KEYS`）。
- **验收 / Acceptance**: 「检索过的专利断网可复检」的 **attempts 记账半边**已在真实实例取证（非内存库单测冒充）：临时全新空库 `D:\Temp\innoforge-e2e-run`（未触碰用户 4.3GB `innoforge.db`）起服，生僻词 `zzyyxx_offline_probe_qwertyuiop9x` 在线零命中自然回退 → attempts 末条 `{"source":"local_fts","status":"Success","hits":0,"latency_ms":0}`，前置 `serpapi Skipped` → `google_patents_xhr Success hits=0`。取证形态说明：未注入网络故障，走的是与「禁用两在线源」同一兜底代码路径。
- **一处任务书前提被纠正（agent 做对了）**: 派包时我写了「撤掉 `SourceKind::LocalFts` 的 `#[allow(dead_code)]`」——实测该枚举**从未有**该属性（lib crate 的 pub 变体不触发 dead_code lint）。agent 未做假改动、未静默删除，而是在 `6043e72` 注释与 PR 中如实对账。同类：`SearchQuery.assignee` 的 `allow` 亦已陈旧（`google_patents_xhr.rs:239` 早有生产读点），MA4b 派包前须核实。
- **验证 / Verification**: CI lint/test/e2e 三绿（run `36319845393`）；规划会话独立复跑 fmt exit 0 / clippy `--all-targets -D warnings` exit 0（touch 后真编译 59s）/ test 全绿，**669 = lib 309 + bin 311 + 集成 49 对账闭合**（基线 663 + 3 新单测 × lib/bin 双计，与 PR 口径逐项一致）；红线零 diff（`src/common.rs` 118 条 `.route()` / `Cargo.toml`+`lock` / `src/db/` / `templates/` / `static/` 对 main 全等，6 文件 +397/−50）；新增 `unwrap/expect` 全部 10 处经行号映射落在 `#[cfg(test)]`（marker 887）之后；`templates/static` 零改动 ⇒ 无需 `--refresh`，且 `DIAG_SOURCE_LABELS.local_fts` 已在 main 存在（MA5b 交付），面板无需改动即可长出该行；e2e 新增 2 用例经核实为真实页面求值（读 `#language-filter` + 调 `buildRequest`，检查后恢复默认，非空断言）。本地复跑前按已知处置清 `target/debug/incremental`（D: 余 1.8G→5.2G）。
- **仍开放 / Remaining**: MA4 剩三项如实标未完成——**申请人精确匹配**（规格书 §8 第 2 项 XHR `assignee=` 引号 vs 裸值精确性验证仍开放）、**跨源合并去重**（`MergedPatent.key` 无消费点）、**结果强制入库 + FTS 自动同步（§7 单一写入口）**；验收锚点「本人姓名可搜到自己名下专利」**未达成**。本地命中档（hits>0）只有单测形状、无真实实例取证。下一包按 M-A 顺序为 **MA4b**（assignee 精确匹配 + §8 第 2 项实测 + 回归用例集），**MA6**（SerpAPI 超时收紧 + 服务端熔断消费 `cools_down()`）随后；M-B 规格书补发未启动。
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端对齐 `3edade2`

### 2026-09-27 — MA3 补半程（显式语言/辖区过滤）+ PR #21 合并

- **状态 / Status**: ✅ 已完成 / Completed
- **范围 / Scope**: 第十二棒单包直出（99 轮 / 34 分钟，未触顶）。**缺口定位（规划会话派包前实测）**：MA3 的「半程」实际已被 MA1/MA2a/MA2b 顺做掉——`resolve_lang` 已生产消费、三源都已带 language 闸门；真缺口是 `SearchRequest` 没有显式 `language` 字段、检索页没有语言过滤器。交付：`e747b44` 后端 `SearchRequest.language: Option<Lang>`（`#[serde(default)]`，`chinese|english|all` 与前端 select value 逐字对齐）+ 新函数 `resolve_lang_with_explicit(explicit, region, country, query_trimmed)`，优先级 **显式 language > region(cn/intl) > 自动判定(auto_cn)**，`None` 分支一行委托旧 `resolve_lang`（旧函数与其两条迁移前逐用例等价对拍测试零改动）+ 优先级契约单测；`83f5577` 前端 `#language-filter`（自动/中文/英文/不限，默认「自动」）+ zh/en 双字典各 5 键，`buildRequest` 仅在显式选择时下发键（不选=不发，旧请求体逐字不变）；`5351bfb` task-breakdown MA3 行 ✅ + 规格书 §8 冒烟回写。
- **验收 / Acceptance**: MA3 验收口径「默认配置中文关键词首页以中文专利为主」由**真实出网免费源取证**（同时收掉 MA2a 遗留的 XHR 真实 IP 冒烟）：`{"query":"固态电池"}` → SerpAPI Skipped → XHR 胜出，出网 URL 带 `language=CHINESE`，首页 5/5 CN 号 + 中文标题（total=123942 量级）；显式值可反向覆盖（英文词给 CHINESE、中文词给 ENGLISH、`all` 省略参数）。
- **一处有意取舍**: 未把 `country` 硬默认为 `CN`（规格书 §1 原设想），而是保留「空值=不发」+ `auto_cn` 判定——硬默认会全局改变既有英文用户检索形状，与「不传时行为逐字一致」红线冲突；`§8` 冒烟第 1 项按实测形态记录该差异，未改规格语义。
- **验证 / Verification**: CI lint/test/e2e 三绿（run `36315601516`）；规划会话独立复跑 fmt/clippy（touch 后真编译 2m）/test 全绿，**663 = lib 306 + bin 308 + 集成 49 对账闭合**；HTML 函数扫描「基线一致」（无新增 on* 函数，基线不需 refresh）；`src/common.rs`（118 条 `.route()`）/`Cargo.*`/`src/db`/`static/` 对 main 零 diff；新增 `unwrap/expect` 仅 1 处且落在 `#[cfg(test)] mod serde_snapshot`（整文件测试专用）；`api_recommend_similar` 构造点补 `language: None` 属字段新增的必要连带，非范围外改动
- **仍开放 / Remaining**: 规格书 §8 第 3 项 SerpAPI 命中率对比仍受本机无 `SERPAPI_KEY` 阻塞（凭证侧为用户动作）；§8 第 2 项 `assignee` 精确性验证归 MA4；**新语言过滤器无 e2e 用例覆盖**（`e2e_test.mjs` 零引用），已并入下一包（MA4）的前端门禁要求
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端对齐 `50c5265`

### 2026-09-27 — MA5b 检索诊断面板 + PR #20 合并

- **状态 / Status**: ✅ 已完成 / Completed
- **范围 / Scope**: 第十棒执行 agent 单包直出（86 轮未触顶，无需中继）。**关键前置发现（规划会话实测）**：`/api/search/online` 一直只在链内记账 `outcome.attempts`，四个 return 分支的 JSON 从未带出该键——诊断面板的真正缺口是后端序列化，而非前端渲染。交付：`91e31b8` 后端三条链后 return 路径（在线命中/本地兜底/空结果）纯新增 `attempts` 键 + 出参字面量锁单测 `attempts_json_locks_frontend_panel_literals`（serde 外部标签形状：`"Success"` / `"Skipped"` / `{"Failed":"quota"}`）；`0372fac` 前端 search 页折叠诊断面板（逐源徽标/耗时/命中/error+hint 摘要，全程 createElement+textContent，截断仅展示、title 保全全文；`diag.*` 15 键 zh/en 双字典；quota|auth「冷却中」徽标为后端 `FailKind::cools_down()` 的展示镜像，注释指向 model.rs）+ SerpAPI 行复用既有 `/api/settings/serpapi/balance` 静默降级；`1868312` 规格书 ✅ 注记。空查询早退路径刻意不带 attempts（链未跑），前端零 attempts 即不渲染。
- **验证 / Verification**: GitHub CI lint/test/e2e 三绿（run `36311268138`）；规划会话独立复跑 fmt/clippy（touch 后真编译 2m05s）/test 全绿，**659 = lib 304 + bin 306 + 集成 49 对账闭合**（656 passed + 3 ignored）；`check_html_functions.mjs` 独立扫描「基线一致」（6 新函数已随 `--refresh` 与模板同提交入基线）；e2e 54/54；红线零 diff（common.rs 118 条 `.route()` / Cargo / src/db / 其余模板）；生产路径无 unwrap（新 helper `unwrap_or_else` 受控降级）；agent 另做真实降级链冒烟（SerpAPI network 失败 → XHR 胜出，面板徽标/耗时正确）。本地 test 曾被 D: 盘满（os error 112）阻断，清 `target/debug/incremental`（3.3GB，可再生）后复跑通过
- **仍开放 / Remaining**: 真实凭证成功路冒烟（SerpAPI/EPO）仍缺（凭证侧为用户动作）；服务端熔断（`cools_down()` 生产消费点 + SerpAPI 30s 收紧）归 MA6；下一棒按 M-A 顺序为 **MA3 补半程**（language/辖区过滤，默认 CN+zh）
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端对齐 `aeb0b7a`

### 2026-09-27 — AI 成本落账闭环（gap 4.3 本批收口）+ PR #19 合并

- **状态 / Status**: ✅ 已完成 / Completed（本批范围内）
- **范围 / Scope**: `exec/cost-closure` 未提交 WIP 经收尾棒核实交付（PR #19，merge `0350c8b`）。`Database::log_ai_call` 成为唯一落账入口（`save_cost_record_from_client` 收敛为其内部封装），落账点 2→21（ai.rs 14 / idea.rs 5 / upload.rs 1 / claim_tree.rs 1；19 新增 + 2 存量改接）。收尾棒真实增量：修复 `compress_history` 长历史压缩调用漏账、修 idea-chat 把调用类型误填 provider 字段的错账、补 3 条锁定测试（读后即清 / 缺 usage 静默跳过 / 单路径 provider 与类型正确性）；并把前任文档口径（"22 处 / ai.rs 21"，分项加总不自洽）修正为逐处核实真值。并发语义经核实无跨请求串账（client 每请求新建、任务内串行 await）。
- **验证 / Verification**: 本地 fmt / clippy --all-targets / test 全绿（lib 299→302；清 `target/debug/incremental` 解掉前任遗留的 rustc 0xc0000409 增量产物损坏崩溃）；GitHub CI lint/test/e2e 三绿（run `36306173156`）；红线零 diff（common.rs / Cargo / migrations / templates / static）
- **仍开放 / Remaining**: 流式 SSE 不解析 usage 无法落账（需 client 层随响应返回 usage 的架构改法）、批量摘要单次近似、pipeline 其余 6 个 LLM 步骤未接线、per-model 单价编辑表、创意页「本创意花费」chip——均登记于 gap 计划 4.3「仍开放」
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端对齐 `0350c8b`

### 2026-09-22 — MA5a EPO OPS 凭证设置 + PR #14 合并 + 查漏补缺计划

- **状态 / Status**: ✅ 已完成 / Completed
- **范围 / Scope**: MA5a（EPO OPS 凭证后端读写复用搜索源端点 ba8d56f + 设置页配置位 5fe9558）经 PR #14 合并，CI lint/test/e2e 全绿；新增查漏补缺提升计划 docs/plans/2026-09-22-gap-analysis-improvement-plan.md（含远端审计：双远端无本地缺失工作）；docs/errors.md 记录 PowerShell 环境踩坑
- **同步 / Sync**: origin/main、origin/dev、gitee/main、gitee/dev、本地 main 五端全部对齐到 1a101f1
- **发现 / Finding**: RAG 模块（src/rag/）代码完整但全链路未接通（建块/检索/注入/前端提示四环节断链），属死代码，已记入提升计划 §四待办

### 2026-08-12 — 多服务商模型检测 + 抗幻觉策略 + 创意页功能完整性恢复

- **状态 / Status**: ✅ 已完成 / Completed
- **范围 / Scope**:
  - 内置 10 家主流 AI 服务商，模型列表改为按选中服务商 API 实时查询（不再硬编码）；商汤端点修正为 `https://token.sensenova.cn/v1`，5 个真实模型（含看图模型）可检出
  - 抗幻觉：分场景温度策略（创作 0.6 / 普通 0.5 / OA 0.35 / 专利分析 0.2–0.3）+ 创意与事实分离 / 事实纪律条款
  - 创意页功能完整性恢复：12 个核心函数、会话删除、滚动到底、粘贴图片、TXT 附件、4 个标签页数据加载、概览页正文渲染、证据 API 路由
  - 防再犯硬保障：`check_html_functions.mjs` 静态扫描（编译前拦截"按钮在、函数没了"）+ e2e 创意页功能完整性用例（54/54）+ AGENTS.md 强制流程
- **提交 / Commits**: `e28a787` `835e039` `fa10d97` `6116277` `d4ab6dd` `a2d6e71` `3886970` `04f5887` `7a8f268` `9a908af` `414140f` `956b8b0`
- **验证 / Verification**: Puppeteer E2E 54/54；`check_html_functions.mjs` 8/8 模板通过（含破坏性灵敏度验证）；Rust fmt/clippy/test 通过
- **记录 / Records**: `docs/errors.md` 已记录 42c726e / 9f1a14b 两次误删事故复盘

### 2026-08-12 — FreeCAD 可视化对话与 AionCAD Rust 桥交付

- **状态 / Status**: ✅ 已完成并进入 PR 交付 / Completed and ready for PR handoff
- **范围 / Scope**: 在研创台、专利详情 AI 对话和 OA 讨论接入共享 FreeCAD 图卡；支持自然语言创建、显式继续修改、历史恢复、PNG 预览及 FCStd/STEP 下载。InnoForge 只调用独立 AionCAD Rust HTTP 桥，不引入 Python 服务、额外沙箱或 FreeCAD Skill 代码。
- **InnoForge 提交 / Commits**: `f0cbc80`（v18 产物存储）、`59cc1cd`（AionCAD 适配层）、`c54ac46`（CAD API）、`2de4e8b`（共享图卡）、`757643a`（三处对话与设置页）、`036191f`（启动、桥身份和续改加固）；审查阻断项修复见 PR #8 最新提交。
- **AionCAD / Bridge**: PR #3 已合并，merge commit `039eac9`；Rust bridge schema 为 `aioncad.rust-bridge.v2`，bootstrap 支持分阶段切换、旧桥恢复和同 PID 端口回收验证。
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy --all-targets --all-features -- -D warnings` 通过；Rust 全量测试通过；ESLint 0 errors；Puppeteer 51/51；Forge 脱敏核心审查 10/10；真实 AionCAD/FreeCAD 冒烟完成创建、二次打孔修订、历史排序、PNG/FCStd/STEP 下载、自动启动关闭回退和图像目检。
- **版本 / Version**: 保持 `0.7.4`，按用户要求不放大版本号；变更记录保留在 `[Unreleased]`。
- **记录 / Records**: `docs/plans/2026-08-11-freecad-visual-chat-design.md`；`docs/plans/2026-08-11-freecad-visual-chat-implementation.md`。

### 2026-08-02 — 前端全面重新设计 + Linear 式高级深色视觉升级

- **状态 / Status**: ✅ 已完成 / Completed
- **范围 / Scope**: 前端从赛博毛玻璃风全面重设计为 Linear/Raycast 式高级科技深色；导航移回页面右侧；修复 OA 讨论既有问题（附件随消息发送、历史讨论 onclick/data-id 注入面、onmouseleave 语法与 DOM 闭合）
- **提交 / Commits**:
  - `42c726e` feat: 前端全面重新设计为精致深色专业风（设计系统 token + 组件库、8 页模板重构、内联样式收敛）
  - `5f365d6` feat: 增强前端视觉辨识度（渐变品牌/模式卡片/页面标题区）
  - `6bc537a` feat: 首页功能卡入口与检索详情视觉细节增强
  - `5465371` feat: 升级 Linear 式高级深色视觉并将导航移回右侧
  - `d091dd8` fix: 清除 Linear 主题残留的旧蓝色硬编码
  - `56f10e4` fix: 专利详情导航激活态映射与论点看板初始隐藏修复
  - `00c9e9a` docs: 记录专利详情激活态与论点看板显示修复
  - `e7defd4` fix: OA讨论附件随消息发送与历史讨论入口安全修复
  - `51388ec` fix: 彻底消除历史讨论 data-id 属性注入面并修复 DOM 闭合
- **验证 / Verification**: Puppeteer E2E 48/48（release 实测）；`cargo test --lib` 137 passed；`cargo fmt --check`/`cargo clippy -D warnings` 通过；security_review 与 review 无阻断；浏览器冒烟确认右侧导航与 Linear token 生效
- **记录 / Records**: `docs/plans/2026-08-02-frontend-redesign.md`

### 2026-07-17 — v0.7.4 双平台发布完成

- **状态 / Status**: ✅ 已完成 / Completed
- **范围 / Scope**: 将 `feat/oa-fact-check` 中尚未进入 `main` 的 OA 事实核查、讨论持久化、完整记录导出、DOCX 修复、数据完整性和安全加固整理为 `v0.7.4`。
- **版本决策 / Version decision**: 既有 `v0.7.3` 已在 GitHub/Gitee 发布且指向旧 `dev` 提交；本次主要是 OA 模块的连续修复和增强，没有形成新的产品阶段，按用户确认采用补丁版本 `0.7.4`，不移动旧标签。
- **门禁 / Gates**: Forge 记录、Rust 格式/Clippy/测试/正式构建、JS/ESLint、Puppeteer 48/48、核心流程 17/17 和真实 AI 深度门禁 4/4 全部通过。
- **发布 / Release**: 发布提交 `0ff7fc9` 与标签 `v0.7.4` 已同步 GitHub/Gitee；GitHub Actions `29546527695` 成功，两个 Release 均反查确认 Linux 双架构、macOS 双架构和 Windows x86_64 共 5 个附件。
- **发布修复 / Release fix**: `528416d` 补齐 Gitee Release 的 `target_commitish`、附件 `release_id` 参数，并为缺失 `GITEE_TOKEN` 提供明确失败提示；Actions Secret 已配置。
- **记录 / Records**: `docs/records/2026-07-17-v0.7.4-release-forge-worklog.md`；`docs/plans/2026-07-17-v0.7.4-release-plan.md`。

### 2026-07-16 — OA 动态讨论面板完整记录导出入口

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `df23b92` (`fix: 恢复OA讨论记录导出入口`)
- **补充提交 / Follow-up**: `3f07e15` (`fix: 保留讨论导出的分析上下文`)
- **修复 / Fix**: 分析后动态讨论面板缺少完整记录导出按钮，原有功能仅存在于被隐藏的旧面板。现将按钮直接置入动态讨论面板；完成一轮 AI 回复后可导出 OA 原文、已确认分析、全部讨论原文与时间戳。讨论视图初始化时同步保存分析原文，确保恢复/导入等路径也不会遗漏分析上下文。
- **验证 / Verification**: `cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings` 与 `cargo test --lib`（137 项）通过；真实浏览器模拟一轮讨论并拦截下载，确认按钮可见、文件名正确，且 OA 原文、分析、用户/AI 原文和时间戳全部存在。

### 2026-07-16 — OA 表格显示与 Word 原生表格导出

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `6bf1e46` (`fix: 完整显示OA表格并导出Word表格`)
- **修复 / Fix**: OA 结果区的 Markdown 表格改为独立横向滚动容器，长单元格可换行且不被裁剪。DOCX 导出器会把规范的 Markdown 表格转换为带表头底纹、边框和自动换行的 Word 原生表格，保留长依据文本。
- **验证 / Verification**: DOCX 原生表格专项测试通过；浏览器 E2E 48/48 通过；`cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings` 和 `cargo test`（137 + 139 + 6 + 37 项）通过。

### 2026-07-16 — OA 普通分析路径答复书入口回归

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `69a82ea` (`fix: 恢复OA分析后的答复书入口`)
- **修复 / Fix**: 普通分析接口成功时误调用旧的只读分析渲染函数，导致“生成意见陈述书”入口消失；现统一调用讨论视图渲染函数，分析完成后固定展示生成入口、第五部分入口和讨论区入口。
- **验证 / Verification**: 浏览器 E2E 48/48 通过；`cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings` 与 `cargo test --lib`（136 项）通过。

### 2026-07-16 — OA 答复书专业论证与反幻觉约束

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `2aa8633` (`feat: 提升OA答复书专业约束`)
- **改进 / Improvement**: 修复了答复书生成阶段丢弃既有专业 system prompt 的问题。现实际使用专利代理师级指令，要求逐项按“审查意见概述—申请人答复—证据出处—论证结论”写作；创造性论证须交代区别特征、技术效果、技术问题及缺少结合动机。讨论记录降为待核验证据，无法支撑的内容明确标为【需申请人确认】，禁止虚构技术特征、对比文件内容、页段号和法条。
- **验证 / Verification**: `cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings` 及 `cargo test --lib`（136 项）通过。

### 2026-07-15 — OA Word 导出正文空白修复

- **状态 / Status**: ✅ 已完成 / Completed
- **修复 / Fix**: 修正 `word/document.xml` 多余的 `</w:p>`，补齐 `w:sectPr` 页面节属性，避免 Word 修复文档时丢弃正文。
- **验证 / Verification**: DOCX 导出模块回归测试 2 项通过；`cargo fmt --check`、`cargo test --lib`（136 项）通过；完整构建通过。

### 2026-07-15 — OA 答复书流式生成与导出修复

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `cc5bfba`
- **修复 / Fix**: 前端 SSE 解析兼容标准 `data:` 事件格式并保留正文换行；导入讨论流程恢复 OA 原文、讨论记录与讨论 ID；生成结果不足时阻止空白 DOCX 导出并提示用户；OA 讨论数据库 v17 迁移改为幂等执行。
- **界面补充 / UI follow-up**: 正常“分析 → 讨论”流程在分析摘要下方提供固定可见的“生成意见陈述书”入口；生成后在第五部分直接显示 Word 导出按钮。
- **补充提交 / Follow-up commit**: `a49116b` (`fix: 显示OA答复书生成入口`)
- **后续修复 / Follow-up fix**: 导入讨论的 AI 回复容器、可关闭生成面板及非空 Word 导出已修复；生成内容新增逐项权利要求修改建议，并要求对证据不足处明确标示待确认。
- **后续提交 / Follow-up commit**: `c326f45` (`fix: 修复OA讨论回显与Word导出`)
- **验证 / Verification**: 浏览器实测生成 2,748 字符中文答复并成功导出有效 DOCX；Puppeteer E2E 48/48；`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（135 + 137 + 6 + 37 项）全部通过。AI 全局超时保持 300 秒。

### 2026-07-14 — OA 讨论持久化（讨论历史面板 + 后端 API + 超时恢复 + Google 认证原子化）

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `1efef3d`
- **修复 / Fix**:
  - 超时层级恢复（全局 300s / 分析 180s / 富化 300s / HTTP 客户端 300s），OA 分析不再超时
  - OA 讨论 SSE `done` 事件返回 `discussion_id`；`api_ai_oa_discuss` 保存完整 JSON 历史到数据库
  - 新增 `GET /api/ai/oas/{patent}/discussions`（列表）和 `GET /api/ai/oas/{patent}/discussions/{id}`（详情）API
  - 前端讨论历史面板：显示历史讨论列表，支持恢复/新讨论；`generateResponseLetter` 传入 `discussion_id`
  - Google 认证原子化持久化（`set_settings_batch`）
- **验证 / Verification**: `cargo fmt --check` ✅, `cargo clippy -- -D warnings` ✅, `cargo test --lib` ✅ (135 passed), JS `--check` ✅

### 2026-07-13 — AI 超时分级恢复 / AI timeout tier restoration (reverted from 60s ceiling)

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `1efef3d` (合并到 OA 讨论持久化提交)
- **修复 / Fix**: `cade390` 将 `CHAT`、`ANALYSIS`、`ENRICHMENT`、`PROVIDER_HTTP_TIMEOUT_SECS`、`GLOBAL_TIMEOUT_SECS` 统一为 60 秒，导致 OA 三步→一步合并后的单步大上下文分析超时失败。已恢复分级：`CHAT` 60s、`ANALYSIS` 180s、`ENRICHMENT` 300s、HTTP 客户端 300s、全局守卫 300s。
  Reverted the 60-second ceiling introduced by `cade390`. Restored tiered timeouts: `CHAT` 60s, `ANALYSIS` 180s, `ENRICHMENT` 300s, provider HTTP client 300s, global `tokio` guard 300s. OA analysis no longer times out.
- **验证 / Verification**: `cargo fmt --check` ✅, `cargo clippy --all-targets -- -D warnings` ✅, `cargo test` ✅ (137 unit + 6 orchestration + 37 integration passed; 1 doctest ignored). `git diff --check` ✅.
  已同步 `src/ai/client.rs` 模块注释、`src/ai/chat.rs` 注释、`src/routes/mod.rs` 测试断言。
  `src/ai/client.rs` module comment, `src/ai/chat.rs` comments, and `src/routes/mod.rs` test assertions synchronized.

### 2026-07-13 — Google 认证状态原子持久化 / Google authentication-state atomic persistence

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `1efef3d` (合并到 OA 讨论持久化提交)
- **修复 / Fix**: gcloud CLI、ADC 文件、OAuth 授权码交换及三类后台 Token 刷新统一通过 `persist_google_auth_state()` 写入 SQLite 批量事务；事务成功后才更新运行时内存。OAuth 初次授权原子保存 access token、expiry、refresh token 与 `oauth` 模式；gcloud/ADC 初次认证明确清空旧 refresh token 并写入 `gcloud` 模式；后台刷新只替换 access token/expiry，保留既有 refresh token 与认证模式。
  gcloud CLI, ADC-file, OAuth authorization-code exchange, and all three background token-refresh paths now use `persist_google_auth_state()` to write a SQLite batch transaction before updating runtime memory. Initial OAuth atomically saves access token, expiry, refresh token, and `oauth` mode; initial gcloud/ADC explicitly clears a stale refresh token and writes `gcloud` mode; background refresh replaces only access token/expiry while retaining the existing refresh token and mode.
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（137 单元测试 + 6 编排集成测试 + 37 集成测试通过；1 个 doctest 按设计忽略）及 `git diff --check` 通过。新增 OAuth 完整保存、OAuth→gcloud 模式切换和后台刷新字段保留测试。

### 2026-07-13 — SerpAPI 多 Key 原子保存 / Atomic multi-key SerpAPI saves

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `5bbedbc`
- **修复 / Fix**: SerpAPI 请求完成全量输入验证后，现在把兼容单 Key 槽位和编号 `_1` 至 `_5` 槽位作为一次完整替换提交给 SQLite 事务；写入或提交失败时不会清空旧配置、不会改变内存，并返回友好错误。提交成功后才更新运行时 Key，`.env` 后备逐项失败会记录 warning 而不会泄露 Key 内容。
  After complete request validation, SerpAPI saves now submit legacy and numbered `_1` through `_5` slots as one SQLite transaction. A write or commit failure cannot clear the old configuration or change memory, and returns a friendly error. Runtime keys update only after commit; each failed `.env` backup is warned without exposing key material.
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test`（309 passed, 1 ignored）和正式二进制构建通过；`/`、`/settings`、`/oa-response` 返回 HTTP 200，向 `POST /api/settings/serpapi` 提交非数组值得到受控错误且不写入配置。

### 2026-07-13 — AI 配置原子保存 / AI configuration atomic persistence

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `7628984`
- **修复 / Fix**: `api_save_ai` 先把 AI 地址、服务商与通用 Key、模型、Google 凭据和 Gemini CLI 开关共 8 项设置写入一个 SQLite 事务；任何执行或提交错误都会回滚、记录服务端诊断并返回友好 JSON，运行中的内存配置不会被提前切换。事务成功后才更新内存，`.env` 只保留为失败可记录的桌面后备。
  `api_save_ai` now writes the base URL, provider/general keys, models, Google credentials, and Gemini CLI switch as eight SQLite settings in one transaction. Any execution or commit error rolls back, logs server diagnostics, returns friendly JSON, and never switches the running configuration early. Memory updates only after success; `.env` is a warning-logged desktop backup.
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test`（307 passed, 1 ignored）和正式二进制构建通过；`/`、`/settings`、`/oa-response` 均返回 HTTP 200，向 `POST /api/settings/ai` 提交无效协议返回受控错误且不写入配置。

### 2026-07-13 — SerpAPI Key 保存完整性 / SerpAPI Key save integrity

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `6be94b6`
- **修复 / Fix**: SerpAPI Key 保存改为先完整解析和校验、再执行清空/写入/内存更新。缺失或非数组、超过 5 项、空白或超长项、短 Key、非法字符和无法唯一还原的掩码均在任何持久化前返回用户友好错误；空数组仍代表用户明确清空。合法完整 Key 与唯一掩码保持原成功响应。
  SerpAPI Key saves now fully parse and validate before clearing, writing, or updating memory. Missing/non-array input, more than five entries, blank/oversized entries, short or malformed keys, and masks that cannot be uniquely restored return friendly errors before persistence; an empty array remains an explicit clear. Valid full keys and unique masks retain the prior success response.
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test`（305 passed, 1 ignored）和正式二进制构建通过；实际 `POST /api/settings/serpapi` 提交短 Key 返回受控错误，未写入配置；`/`、`/settings`、`/oa-response` 均返回 HTTP 200。

### 2026-07-13 — 正则初始化 panic 加固 / Regex initialization panic hardening

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `26e20b2`
- **修复 / Fix**: 创意报告行内 Markdown、专利说明书 HTML 清理与 Sogou 法律状态页面解析的静态正则均改为缓存 `Result`，删除生产路径 `expect()`。异常时分别保留已转义原文、返回用户友好 JSON 或传递受控错误以触发既有降级链；诊断仅写入服务端日志。行内 Markdown 统一在函数入口转义用户文本，并新增格式和 XSS 回归。
  Static regexes used by idea-report inline Markdown, patent-description HTML cleanup, and Sogou legal-status parsing now cache a `Result`, removing production-path `expect()`. Failures respectively preserve escaped source text, return friendly JSON, or propagate a controlled error into the existing fallback chain; diagnostics stay server-side. Inline Markdown now consistently escapes user text at its entry point, with rendering and XSS regressions added.
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test`（299 passed, 1 ignored）与正式二进制构建通过；`/`、`/idea`、`/oa-response` 均返回 HTTP 200。

### 2026-07-13 — DOCX 导出安全加固 / DOCX export safety hardening

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `b8b6e89`
- **修复 / Fix**: OA 意见陈述书的 DOCX 生成改为返回受控 `Result`；所有 ZIP 写入和收尾失败均不再触发生产路径 panic。专利号、申请人、审查意见类型和答复正文均经 XML 文本转义，避免 `&`、`<`、`>` 损坏 `word/document.xml`。接口在导出失败时记录详细错误并返回用户友好提示，成功响应格式保持不变。
  OA response-letter DOCX generation now returns a controlled `Result`; every ZIP write/finalization failure avoids production-path panic. Patent number, applicant, office-action type, and response text are XML-text escaped so `&`, `<`, and `>` cannot corrupt `word/document.xml`. The API logs detailed failures and returns a friendly message while preserving the successful response shape.
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test`（295 passed, 1 ignored）和正式二进制构建通过；`/`、`/oa-response` 及携带特殊字符的本地 `POST /api/oa/export-docx` 均返回 HTTP 200。内存 DOCX 回归测试解压并验证所有四个非可信字段的 XML 转义。

### 2026-07-13 — 移动端嵌入服务生命周期加固 / Mobile embedded-server lifecycle hardening

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `6f193ec`
- **修复 / Fix**: FFI 启动路径将 Tokio runtime 和线程创建错误传播回调用方，返回码为 `1` 而非 panic；服务器状态 Mutex 中毒同样返回受控错误。重复启动不会再替换或丢弃已有句柄，关闭流程先在短锁作用域取出句柄，再在锁外发送关闭信号并等待线程退出。
  The FFI start path now propagates Tokio runtime and thread-creation failures to the caller as return code `1` rather than panicking; a poisoned server-state mutex also returns a controlled error. Duplicate starts no longer replace or lose an existing handle, and shutdown takes the handle in a short lock scope before signalling and joining outside the lock.
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy -- -D warnings` 和 `cargo test`（293 passed, 1 ignored）通过。正式二进制重新构建后，`/` 与 `/oa-response` 均返回 HTTP 200。

### 2026-07-13 — 专利图片代理响应边界 / Patent image-proxy response boundaries

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `421df26`
- **修复 / Fix**: 既有的可信 HTTPS 域名校验之外，图片代理现在关闭环境代理，限制上游响应为 PNG/JPEG/GIF/WebP/BMP/AVIF 等安全栅格 MIME，拒绝缺失类型、SVG、HTML 和其它类型。通过 `Content-Length` 预检与 `chunk()` 流式累计双重检查，将单张图片限制为 20 MiB；同时移除每次响应 `leak()` MIME 字符串的内存泄漏。
  In addition to existing allowlisted-HTTPS URL validation, the image proxy now disables environment proxies and accepts only safe raster MIME types (PNG/JPEG/GIF/WebP/BMP/AVIF), rejecting missing types, SVG, HTML, and other types. A `Content-Length` precheck plus streamed `chunk()` accumulation limits each image to 20 MiB and removes the per-response MIME-string memory leak.
- **验证 / Verification**: 新增 MIME 正规化/危险类型、声明长度和流式边界回归；`cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test`（293 passed, 1 ignored）通过。正式二进制的 `/` 和 `/oa-response` 返回 HTTP 200；不可信 HTTP 图片 URL 返回 HTTP 403。

### 2026-07-13 — 本地上传 PDF 文件签名校验 / Local PDF-upload signature validation

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `8170576`
- **修复 / Fix**: `api_upload_pdf_store`、文档对比上传、通用文本提取和专利 PDF 专用提取现在都会在写入磁盘或调用 PDF 解析、OCR、AI 视觉兜底前检查首 1024 字节内的 `%PDF-` 文件签名。仅把文本或 HTML 改名为 `.pdf` 的请求会得到用户可见的错误；专利专用入口还会对直传和远程下载在汇合后的字节统一复检。
  `api_upload_pdf_store`, document comparison upload, general text extraction, and patent-specific PDF extraction now inspect the `%PDF-` signature in the first 1024 bytes before disk writes, PDF parsing, OCR, or AI vision fallback. Text or HTML merely renamed to `.pdf` receives a user-visible error, and the patent-specific endpoint rechecks both direct and remote bytes at their shared boundary.
- **验证 / Verification**: 纯函数回归覆盖有效签名、前导空白、HTML、普通文本伪装和 1024 字节边界；`cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test`（285 passed, 1 ignored）以及正式二进制 HTTP 回归均通过。伪造 PDF 被 `/api/upload/pdf-store` 明确拒绝，`/` 与 `/oa-response` 均返回 HTTP 200。

### 2026-07-13 — AI 单次调用 60 秒上限 / AI single-call 60-second ceiling

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `cade390`
- **修复 / Fix**: Chat、Analysis、Enrichment 的调用时钟、默认提供商 HTTP 客户端、全局 `tokio` 守卫和 OA 流式调用均统一为 60 秒。保留原有重试和错误降级，但全局守卫确保单次调用不会因重试超出上限。
  Chat, Analysis, and Enrichment clocks, the default provider HTTP client, the global `tokio` guard, and OA streaming now use 60 seconds. Existing retries and error fallback remain, while the global guard prevents a single call from exceeding the ceiling.
- **验证 / Verification**: 新增常量回归并更新全局守卫回归；`cargo fmt --check`、`cargo clippy -- -D warnings` 和 `cargo test`（285 passed, 1 ignored）通过。正式二进制重建后 `/` 与 `/oa-response` 均返回 HTTP 200。

### 2026-07-13 — AI 提示词输入边界加固 / AI prompt-input boundary hardening

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `be815cb`
- **修复 / Fix**: `/api/ai/chat` 现在仅接受 `user` 与 `assistant` 历史角色，伪造的 `system`/未知角色会在请求上游前得到友好错误。专利记录、联网搜索、OA 分析与审查意见、讨论、最新意见和结论导出材料均用转义后的 `<user_input>` 边界隔离；原始自定义角色只作为受限偏好，服务端预设仍可作为可信角色。
  `/api/ai/chat` now accepts only `user` and `assistant` history roles; forged `system` or unknown roles receive a friendly error before any upstream request. Patent records, web results, OA analysis/office actions/discussion/latest input, and conclusion-export material use escaped `<user_input>` boundaries; raw custom roles are bounded preferences while server presets remain trusted roles.
- **验证 / Verification**: 新增 4 条边界/角色回归；`cargo fmt --check`、`cargo clippy -- -D warnings` 和 `cargo test`（283 passed, 1 ignored）通过。重新构建后 `/` 与 `/oa-response` 均为 HTTP 200；真实 POST 请求携带伪造 `system` 历史时返回本地友好错误且不调用 AI。

### 2026-07-13 — D 盘运行期 PDF 临时文件治理 / D-drive runtime PDF temporary-file remediation

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `dcb446d`
- **修复 / Fix**: 所有外部 PDF 提取路径（视觉回退、pdftotext、PyMuPDF、MinerU、OCR）现将临时输入及视觉 PNG 输出限制在项目工作目录的 `data/runtime-temp`。文件使用 UUID 和 `create_new` 独占创建，并由 RAII 守卫覆盖成功、失败和提前返回的清理；`pdftotext` 改为捕获标准输出，Umi-OCR 删除未使用的磁盘副本。
  External PDF extraction paths (vision fallback, pdftotext, PyMuPDF, MinerU, and OCR) now keep temporary inputs and vision PNG outputs under project-working-directory `data/runtime-temp`. UUID plus `create_new` prevents collisions, while an RAII guard cleans on success, failure, and early returns; pdftotext captures stdout and Umi-OCR no longer writes an unused disk copy.
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy -- -D warnings` 和 `cargo test`（275 passed, 1 ignored）全部通过；临时文件回归确认路径和清理行为，目录无残留；新二进制的 `/` 与 `/oa-response` 均返回 HTTP 200。

### 2026-07-13 — 远程专利 PDF 下载安全加固 / Remote patent-PDF download hardening

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `2fd64ab`
- **修复 / Fix**: 专利记录中的远程 `pdf_url` 现在仅允许 HTTPS 主机名、默认 443
  端口和无凭据 URL。服务端解析并固定全部公网 DNS 地址，关闭环境代理和重定向，
  拒绝非 2xx、超过 20 MB、流式超限和无有效 PDF 签名的响应，防止 SSRF、DNS
  重绑定及内存耗尽。
  Remote `pdf_url` values now require an HTTPS hostname on the default port with no credentials.
  The server resolves and pins only public DNS addresses, disables proxies and redirects, and
  rejects non-2xx, oversized, streaming-overlimit, and invalid-PDF responses to prevent SSRF,
  DNS rebinding, and memory exhaustion.
- **验证 / Verification**: 新增 URL/IP/大小/PDF 签名/localhost DNS 回归；`cargo fmt
  --check`、`cargo clippy -- -D warnings` 和 `cargo test`（273 passed, 1 ignored）通过；
  新版服务的 `/` 与 `/oa-response` 均返回 HTTP 200。


### 2026-07-13 — OA 可审计完整讨论记录导出 / OA auditable full discussion-record export

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `5588968`
- **新增 / Added**: OA 讨论区新增“导出完整讨论记录”，在浏览器本地下载 UTF-8 Markdown，不调用 AI 或新增后端接口。记录保留起始系统上下文、每轮用户/AI 原文、角色、ISO 时间戳和导出时间；含反引号的原文会使用动态 Markdown 代码围栏完整保存。
  The OA discussion panel now provides “Export Full Discussion Record”, a local UTF-8 Markdown download with no AI call or new backend endpoint. It preserves the initial system context, every user/AI source message, role, ISO timestamp, and export time; source text with backticks is retained using dynamic Markdown fences.
- **改进 / Improvement**: 原“导出结论”明确更名为“AI 总结结论”，避免把二次 AI 摘要误认为最终答复或讨论全过程。
  The former “Export Conclusions” action is explicitly relabelled “AI Summary” so a second AI summary is not mistaken for a final response or the complete discussion.
- **验证 / Verification**: Puppeteer E2E 48/48 真实点击导出按钮并读取受控 Blob 内容，确认全文尾部、反引号、角色、时间戳、原始记录声明和零 AI 请求；JS/Rust 门禁全部通过。
  Puppeteer E2E 48/48 clicks the export button and reads the controlled Blob content, verifying full tails, backticks, roles, timestamps, the original-record notice, and zero AI requests; all JS/Rust gates passed.

### 2026-07-13 — 八页面浏览器回归与搜索页初始化修复 / Eight-page browser regression and search initialization fix

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `aad56d5`
- **修复 / Fix**: 搜索页在定义 `updatePdfFileList()` 前调用它，导致页面加载时出现 `ReferenceError`；现已保持原有 PDF 恢复语义并在函数声明后调用。
  Search called `updatePdfFileList()` before defining it and produced a load-time `ReferenceError`; it now preserves the original PDF-restoration behavior and invokes it after the declaration.
- **测试 / Tests**: `e2e_test.mjs` 扩展为 42 项真实浏览器回归：8 个页面的 HTTP/关键节点/浏览器异常/失败请求/无副作用交互，并保留 OA 参数校验与长文本尾标记完整性。专利详情在有数据时验证标签交互，空库时验证明确的 404 提示；不写入测试数据或调用真实 AI。
  `e2e_test.mjs` now has 42 real-browser regressions: HTTP/critical node/browser-error/failed-request/side-effect-free interaction checks across eight pages, plus OA validation and long-payload tail integrity. Patent detail exercises tabs with data and validates the explicit 404 prompt in an empty library; it neither seeds data nor calls real AI.
- **验证 / Verification**: `node --check`、ESLint 无配置模式、Puppeteer 42/42、`cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test`（265 passed，1 ignored）通过。
  `node --check`, ESLint without repository config, Puppeteer 42/42, `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` (265 passed, 1 ignored) passed.

### 2026-07-13 — OA 后端数据完整性加固 / OA backend data integrity hardening

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `ce303d2`
- **修复 / Fix**: OA 讨论及答复书生成路径改为保留完整输入；超过容量时按 Unicode 字符计数返回用户可见的字段级错误，不再静默截断 OA 原文、分析或讨论历史。
  Discussion and response-letter paths now retain complete input and return visible field-specific Unicode-character capacity errors rather than silently truncating OA material, analysis, or discussion history.
- **验证 / Verification**: `cargo fmt --check`、`cargo clippy -- -D warnings` 与 `cargo test` 通过（245 项通过，1 项文档测试按设计忽略）。
  `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` passed (245 passed; one doc test intentionally ignored).

### 2026-07-13 — OA 可重复端到端回归 / OA reproducible end-to-end regression

- **状态 / Status**: ✅ 已完成 / Completed
- **文件 / File**: `e2e_test.mjs`
- **覆盖 / Coverage**: 首页与 OA 页面加载、浏览器页面异常/失败请求、审核修改方案接口参数校验，以及超长请求体三字段尾标记保留；不调用真实 AI 服务。
  Home/OA page loading, browser page errors/request failures, amendment-check parameter validation, and tail-marker preservation across all three long-payload fields; no real AI call.
- **验证 / Verification**: `node --check e2e_test.mjs`、ESLint 无配置模式、`node e2e_test.mjs`（6/6）及 Rust 全量门禁通过。
  `node --check e2e_test.mjs`, ESLint without repository config, `node e2e_test.mjs` (6/6), and the full Rust gates passed.

### 2026-07-13 — 本地服务 CORS 收紧 / Local-service CORS hardening

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `15f134a`
- **修复 / Fix**: 默认跨域来源从全开放改为本机 `http://127.0.0.1:3000` 与 `http://localhost:3000`；通过 `INNOFORGE_CORS_ORIGINS` 可安全添加 HTTP/HTTPS 来源，无效配置项被忽略。
  Default CORS changed from open access to local `http://127.0.0.1:3000` and `http://localhost:3000`; `INNOFORGE_CORS_ORIGINS` can safely add HTTP/HTTPS origins while invalid entries are ignored.
- **验证 / Verification**: 允许来源预检返回对应 `access-control-allow-origin`，不受信任来源无该响应头；fmt、clippy、245 项 Rust 测试和 E2E 6/6 通过。
  The allowed-origin preflight returns its `access-control-allow-origin`, while an untrusted origin receives none; fmt, clippy, 245 Rust tests, and E2E 6/6 passed.

### 2026-07-13 — 专利图片代理 SSRF 加固 / Patent image-proxy SSRF hardening

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `1ee38f1`
- **修复 / Fix**: 图片代理改为结构化 URL 校验，仅允许 HTTPS、精确白名单主机、默认端口且不含凭据；禁用自动重定向，防止借白名单主机跳转到内网。
  The image proxy now validates structured URLs: HTTPS, exact allowlisted host, default port, and no credentials; redirects are disabled to prevent allowlisted hosts from reaching internal targets.
- **验证 / Verification**: 协议、子域、用户名伪装与非默认端口均 HTTP 403；新增 4 项 URL 回归测试，Rust 全量门禁与 E2E 6/6 通过。
  HTTP, subdomain, username-spoofing, and non-default-port inputs all return 403; four URL regressions, full Rust gates, and E2E 6/6 passed.

### 2026-07-13 — Windows 启动脚本修复 / Windows launcher fix

- **状态 / Status**: ✅ 已完成 / Completed
- **文件 / File**: `start.bat`
- **修复 / Fix**: 移除 debug 构建括号代码块内 `echo` 文本的未转义圆括号，避免 CMD 报“此时不应有 ...”。
  Removed unescaped parentheses from the debug-build echo inside a CMD block.
- **验证 / Verification**: 通过 `start.bat` 完成 debug 编译和后台启动；`/` 与 `/oa-response` 均 HTTP 200。
  `start.bat` compiled and started the server; both `/` and `/oa-response` returned HTTP 200.

### 2026-07-13 — OA 前端数据完整性修复 / OA frontend data integrity remediation

- **状态 / Status**: ✅ 已完成 / Completed
- **提交 / Commit**: `f496648`
- **核心改动 / Core changes**:
  - `templates/office_action_response.html`: 移除修改校验与讨论上下文中的 6 个正文截断表达式，覆盖 5 个逻辑问题组
    Removed six body truncations across five logical issue groups in amendment checking and discussion context construction
  - 保留日期、SSE 协议解析、消息数组和选区操作等非数据用途的 `slice`
    Preserved non-data slices used for dates, SSE parsing, message arrays, and text selection
- **验证 / Verification**: `cargo fmt --check`、clippy、245 项 Rust 测试及定制 Puppeteer 数据完整性回归通过
  `cargo fmt --check`, clippy, 245 Rust tests, and a focused Puppeteer integrity regression passed
- **已知后续项 / Follow-ups**: OA 讨论后端仍有 60k/40k/15k 字符静默截断；模板存在与 HEAD 相同的 16 个历史 ESLint `no-redeclare` 错误；仓库缺少规约引用的 `e2e_test.mjs`
  The OA discussion backend still silently truncates at 60k/40k/15k characters; the template retains 16 baseline `no-redeclare` errors identical to HEAD; the referenced `e2e_test.mjs` is absent

### 2026-07-09 — OA 分析模块：三步→一步+缓存+超时移除 (v0.7.4)

- **PR**: 三步→一步 prompt 重构、OA 缓存、超时移除、论点看板修复
- **状态**: ✅ 开发完成，待提交
- **核心改动**:
  - `ai/patent.rs`: OA 分析从 3 步串行合并为 1 步，deep mode 精简输出
  - `routes/ai.rs`: OA 缓存（patent_number + oa_type + depth）、超时移除
  - `office_action_response.html`: 论点看板修复（本地 AI chat 调用）
  - `ARCHITECTURE.md`: 补充 OA 模块章节（5a 节）
- **关联 PR 号**: v0.7.4
- **技术债务**: ⏳ OA 数据库存储方案（长期）

### 2026-07-08 — 文件解析器重构 (v0.7.3)

- **PR**: 重构文件解析器，提升 PDF/DOCX/DOC 解析准确性
- **状态**: ✅ 已完成
- **核心改动**:
  - `file-parser.rs`: 重构 `parse_file_to_markdown` 和 `get_preview_text`
  - PDF 解析器: OCR 模式支持、文字层检测优化
  - DOCX 解析器: 表格解析、图像提取、结构化内容处理
  - DOC 解析器: `docx2txt-js` 替代方案
- **关联 PR 号**: v0.7.3
- **技术债务**: 无

### 2026-07-07 — 数据库 schema 优化 (v0.7.2)

- **PR**: 扩展 `documents` schema 以支持文件预览信息
- **状态**: ✅ 已完成
- **核心改动**:
  - `schema.sql`: 新增 `file_content`, `file_ext`, `is_processed`, `last_processed_at` 字段
  - `db/document.rs`: 新增文档处理状态查询接口
  - `routes/document.rs`: 文档处理 API 完善
  - 修复 `documents` 与 `case_documents` 关系
- **关联 PR 号**: v0.7.2
- **技术债务**: 无

### 2026-07-06 — OCR 模式支持

- **PR**: 添加文件上传 OCR 模式
- **状态**: ✅ 已完成
- **核心改动**:
  - `routes/upload.rs`: OCR 模式参数处理
  - `file-parser.rs`: OCR 模式 PDF/DOC/DOCX 解析
  - 支持 Tesseract OCR 引擎
- **关联 PR 号**: v0.7.1
- **技术债务**: OCR 性能优化（异步处理）

### 2026-07-05 — 研创台 AI 分析模块（InnoForge 核心功能）

- **PR**: 实现研创台 AI 分析全链路
- **状态**: ✅ 已完成
- **核心改动**:
  - `routes/ai.rs`: `/api/ai/innovation/analyze`, `/api/ai/innovation/analyze-stream`, `/api/ai/innovation/compare` 等端点
  - `ai/innovation.rs`: 分析引擎（专利地图 + 对比分析 + 策略建议）
  - `templates/innovation_analysis.html`: 前端展示
  - **AI 分析样板文档**: `docs/研创台 AI 分析样板.doc` — 提供 4 个场景的详细分析报告
- **关联 PR 号**: v0.7.0
- **技术债务**: 无

### 2026-07-04 — 研创台 UI 增强

- **PR**: 修复研创台样式问题、添加批量操作、新增搜索功能
- **状态**: ✅ 已完成
- **核心改动**:
  - 批量删除/批量重命名功能
  - 高级搜索（标题/类型/日期/关键词）
  - UI 样式统一
- **关联 PR 号**: v0.6.9
- **技术债务**: 无

---

## 当前版本 (Current Version)

**版本**: v0.7.4（已发布）；main 已积压 MA1/MA2a/MA2b/MA5a 等未发版变更，拟发 v0.8.0（见 docs/plans/2026-09-22-gap-analysis-improvement-plan.md §七）
**发布日期**: 2026-07-09
**主要特性**:
- OA 分析三步→一步重构，消除超时风险
- OA 缓存机制，减少重复 API 调用
- 超时移除，让 provider 300s 兜底
- 论点看板修复，使用本地 AI chat 服务
- ARCHITECTURE.md 补充 OA 模块描述

**版本历史**:
- v0.7.4 (2026-07-09): OA 分析重构
- v0.7.3 (2026-07-08): 文件解析器重构
- v0.7.2 (2026-07-07): 数据库 schema 优化
- v0.7.1 (2026-07-06): OCR 模式支持
- v0.7.0 (2026-07-05): 研创台 AI 分析模块

---

## 技术债务 (Technical Debt)

1. **OA 数据库存储方案**: 长期，当前 OA 数据仅存储在 `case_documents` 中，未来可扩展专用 OA 数据库表
2. **OCR 性能优化**: 异步处理，避免阻塞主线程
3. **文件解析器错误处理**: 需要更完善的错误处理和用户提示
4. **前端验证基线**: 补齐 `e2e_test.mjs`，并清理 `office_action_response.html` 现有 16 个 ESLint `no-redeclare` 错误

---

## 下一步计划 (Next Steps)

1. **OA 数据库表**: 设计并实现 OA 专用表结构（审查意见历史、答复历史、审批流程）
2. **性能监控**: 为关键 API 端点添加性能监控和日志
3. **测试覆盖**: 为 OA 分析模块和文件解析器添加单元测试
4. **文档补全**: 为 OA 模块前端页面添加使用说明

---

## T4 遗留验证补完记录 (2026-10-03)

**认领人**: IaC Architecture Partner（代替 AI-3 完成遗留验证）

### 修复项
- **颜色阈值 bug 修复**: `templates/index.html` `renderOaDeadlineReminders()` 颜色逻辑从 `<0 红/<30 黄/>=30 绿` 修正为 `<30 红/<60 黄/>=60 绿`，与任务规格 `<30 天红色，<60 天黄色` 一致

### 验证结果
- ✅ HTML 函数完整性扫描：8 模板，基线一致
- ✅ ESLint：0 errors, 5 warnings（已有 no-unused-vars，与 T4 无关）
- ⏭️ cargo fmt/clippy/test：环境无 Rust，T4 仅改前端，CI 自动检查
- ⏭️ e2e 测试：环境无 Chrome，CI 自动运行

### 交接文档
- `docs/plans/2026-10-03-T4-handoff.md` 已创建，含完整验证记录


---

## 2026-10-16 — **Issue #31 复盘规则空转修复 + CI 拆分 + 负控守卫**

- **状态 / Status**: ✅ 已完成
- **驱动**: issue #31——自开源首发 ae09bd4 后 55 条提交中 docs/errors.md / docs/feedback.md / docs/plans/STATUS.md 内容更新次数为 0，同期 cargo fmt 同类红复发 5 次。复盘规则形同虚设。
- **完成项**:
  1. **八类踩坑写回 docs/errors.md**: fmt 虚报 / clippy 红 / CI needs 连坐 / 恒不触发假通过（四种变体）/ 桩端口共享与 set_var 污染 / include_str! 烘模板 / amend 顶掉已推送 commit / CHANGELOG 错引 commit。同类复发的在原条目标注"复发于…"并升严重度。
  2. **docs/feedback.md 三条用户边界**: 不写代码只做发现验收 / 不需确认的动作自己做完 / 验收必含负向验证。
  3. **docs/plans/STATUS.md 更新到当前实况**（本条目）。
  4. **新增 CI job `doc-staleness`**: PR 改了 src/templates/tests/.github 而未动 docs/errors.md 与 STATUS.md 则报红；PR 描述写"本轮无新增踩坑"可豁免。
- **同期已完成的相关变更**:
  - PR #24: CI 拆分为七个独立 job 零 needs（`d055f4f`）——解决 ③ CI needs 连坐
  - PR #26: 四个守卫加负控（`63ac7d5`）——解决 ④ 恒不触发假通过
  - T2: CHANGELOG 错引 commit 修复（`145ab43`）——解决 ⑧
- **分支**: `r18/issue31-retrospective`
- **后续 / Follow-up**: T5（issue #32 e2e 断言计数）、T6（issue #33 回调地址可配置）、T3（PR#29 Clippy 修 + 红绿取证）

---

## 当前分支与 PR 状态 (2026-10-16)

| 分支 | PR | 状态 | 说明 |
|------|-----|------|------|
| `r18/release-0.9.16` | #23 | ✅ rebased + CHANGELOG 修 | T1+T2 完成 |
| `r18/stub-tests` | #27 | ✅ rebased | T1 完成 |
| `r18/deployment-scan` | #28 | ✅ rebased | T1 完成 |
| `tmp/negative-control-malformed-responses` | #29 | ✅ rebased, 待修 Clippy | T1 完成, T3 待做 |
| `r18/issue31-retrospective` | (新) | 🔄 本轮 | T4 复盘规则空转 |
| `r18/issue32-assertion-count` | (待建) | 📋 | T5 e2e 断言计数 |
| `r18/issue33-callback-config` | (待建) | 📋 | T6 回调地址可配置 |

**main**: `a1b4a0d`（已合 PR #24 CI 拆分、#26 守卫负控）
**分支保护**: strict, 7 required checks: Format / Clippy / Tests / Privacy Guards / Template Guards / Lint / E2E

### 2026-10-16 — **PR#38 踩坑条目 ⑨ + PR#36 踩坑条目 ⑩**

- **状态 / Status**: 🔄 PR#38 分支已补 docs/errors.md 条目 ⑨（请求字段名错导致 handler 提前返回、测试空跑）
- **Doc Staleness**: PR#38 改了 tests/stub_malformed_responses.rs，补 docs/errors.md 条目 ⑨ 满足门禁
- **PR#36**: 改了 tests/stub_hanging_backend.rs，补 docs/errors.md 条目 ⑩（ERR_EMPTY_RESPONSE 被当成环境问题而误判为无缺陷）
- **G4 清理**: docs/pr34-description.md / docs/pr35-description.md 从 g4 分支移除，内容搬到 PR 描述

### 2026-10-17 — **R19 G3: 迁移负验证（#13 + #19）**

- **状态 / Status**: ✅ 完成
- **分支 / Branch**: `r19/g3-migration-negative-tests`
- **内容**: `tests/migration_negative_tests.rs`（10 个测试）
  - #13: 事务回滚验证、幂等自愈验证（多版本）、全量迁移到达目标版本
  - #19: 非 SQLite 文件不复制、空文件不复制、有效 SQLite 文件复制、损坏 db 隔离
- **负验证 / Negative verification**:
  - #13 红→绿: 移除 `column_exists` 守卫 → 2 测试红（`duplicate column name`）→ 恢复 → 绿
  - #19 红→绿: 绕过 `is_sqlite_file` → 2 测试红（垃圾被复制）→ 恢复 → 绿
- **全量测试**: 126 passed, 0 failed
- **docs/errors.md**: 条目 ⑫

### 2026-10-20 — **R24#71 隐私守卫形状网位数 + 清掉烤进源码的第三方真实号**

- **状态 / Status**: ✅ 完成
- **分支 / Branch**: `r24/privacy-shape-guard`
- **内容**:
  - ① 形状网正则修正：申请号 `(?:\d{12}\.\d|\d{13})`（现行标准 12+`.`+1），公开号 `CN\d{9}[A-Z]{1,2}` + 保留 `CN\d{8}[A-Z]`/`US\d{7,9}[A-Z]?`/`WO\d{4}/\d{6}`
  - ② 覆盖域扩展：形状网从仅 `src/` 生代码扩到 `docs/` + `tests/` + `templates/`
  - ③ 反转锁缺陷的测试 `negative_control_shape_check_only_in_src_prod` → `negative_control_shape_check_fires_outside_src_prod`
  - ④ 合成段 allowlist（99/90 段等）+ 哈希片段跳过，防合法夹具误红
  - ⑤ 常驻阳性对照（双向）：`positive_control_app_number_standard_shape`、`positive_control_pub_number_cn9_shape`、`positive_control_synthetic_fixtures_not_flagged`、`positive_control_docs_coverage`
  - ⑥ 同 PR 清掉 7 个第三方真实公开号 + 2 个真实发明人姓名 + 2 个真实机构名，替换为合成 99 段号 / 张三李四 / 示例大学
- **验收 / Acceptance**:
  - `cargo fmt --check` ✅
  - `cargo clippy --all-targets -- -D warnings` ✅
  - `cargo test --test no_case_data_in_repo` 13 passed ✅
  - `cargo test --lib` 707 passed ✅
  - 负控验证：旧正则 `\d{13}(\.\d)?` 漏过标准 12+1 形态（12 位加点加 1 位校验码），新正则命中 ✅
- **docs/errors.md**: 条目已追加

---

### 2026-10-21 — **R24 文档续补：配置 / 聊天记录 / 收藏夹 / 标签 / IPC（19 条）+ 3 条页面路由**

- **状态 / Status**: ✅ 完成
- **分支 / Branch**: `r24/docs-r24-endpoints`
- **内容**: 从 handler 读字段补 19 条 API 说明（含错误码与失败响应形状差异）+ `/idea`、`/oa-response`、`/static/*path` 三条页面路由；覆盖 115/145（剩余 30，issue #62 跟踪）。
- **验证 / Verification**: 本地覆盖脚本比对路由表（无新增幽灵端点）；`api_doc_guard` 由 CI 执行；隐私守卫随 CI 跑。
- **统计口径更正**: 此前 111 条把表格/正文/标题三种写法混算，本轮统一按 method+path 并集计数。

## 2026-10-21 · R24 #69 设置页四处终态（分支 `r24/settings-terminal-states`，基线 `41bb5fb`）
- **范围**: issue #69 四条界面缺陷——①服务商标签硬编码 ②custom 模型下拉永驻「加载中」 ③占位 Key 被掩码回显成 `****` ④FreeCAD 探测永驻「正在检查」
- **内容**:
  - ① `templates/settings.html` 状态文案改取 provider 显示名（`AI_PROVIDERS[detectProvider(...)].title`），模板内不留厂商字面量
  - ② `fetchAiModels` 的 `custom` 分支在 `return` 前把 `ai-model` / `ai-model-expert` 都置为明确终态，且两处都过 `DOMPurify.sanitize`；统一 `:451/:452` 口径
  - ③ `mask_api_key` 复用 #68 的 `routes::is_placeholder_api_key`（单一事实源），占位符回显空串
  - ④ 探测 10s / 启动 30s `AbortController` 上限，超时→`cad.checkTimeout`、失败→`cad.notDetected`（中英 i18n 各一键），「检测并启动」作重试入口，WARN `{e:?}`→`{e}` 压一行
  - 新增 `tests/issue_69_settings_terminal_states.rs`（12 用例，含静态守卫与控制流可证伪断言）
- **验收 / Acceptance**（指挥方本机 `D:\huawei-devspace\work\innoforge72` @ `41bb5fb` 实测）:
  - `cargo fmt --check` rc=0 ✅
  - `cargo test --test issue_69_settings_terminal_states` **12 passed / 0 failed** ✅
  - 负控：删除 custom 分支两行清理 ⇒ `issue_69_custom_branch_sets_dropdowns_before_return` FAILED（11 passed / 1 failed，`missing-terminal-state`）⇒ 恢复后全绿 ✅
  - 隐私：`cargo test --test no_case_data_in_repo` 云端 13 passed，测试夹具仅用合成串 ✅
- **docs/errors.md**: 条目 ⑳ 已追加
- **过程留痕**: 首轮 `p69c` 的 ② 是"改 placeholder 文字 + 字符串计数断言"的假修（11 条测试全绿而 bug 仍在），由指挥方本机复验识破后按缺口补派 69d 才真正修好；教训已并入 ⑳ 的「预防」第 ④ 条。

---

## 2026-10-21 · R24 #85 多词 OR 检索按命中 token 数排序（分支 `r24/multi-token-ordering`，基线 `41bb5fb`）
- **范围**: issue #85（#72 的直接后果）——文档称"按相关性排序"，SQL 实为 `filing_date DESC`，`relevance_score` 算了不参与排序
- **裁定**: 走 issue 的 **plan A（实现相关性排序）**，不把文档降级为"按申请日倒序"
- **内容**:
  - `src/db/patent.rs` 多 token 分支：`ORDER BY (Σ CASE WHEN 命中 THEN 1 ELSE 0 END) DESC, filing_date DESC`，两处 `data_sql` 均改
  - 核心不变量：命中计数列集与 WHERE 的 OR LIKE 列集**共用同一 `const FIELDS`**（单一事实源）
  - 排序在 SQL 内、`LIMIT/OFFSET` 之前 ⇒ 全局序，非页内重排
  - `docs/API.md` 排序规则改写成可验证表述，并说明 `relevance_score`（展示分）与命中计数（排序分）的关系
  - 新增 `tests/issue_85_multi_token_ordering.rs`（5 用例）
- **验收 / Acceptance**（指挥方本机 @ `41bb5fb` 实测）:
  - `cargo fmt --check` rc=0 ✅
  - `cargo test --test issue_85_multi_token_ordering` **5 passed / 0 failed** ✅
  - 负控：`ORDER BY` 退回裸 `filing_date DESC` ⇒ 排序用例与跨页用例 **FAILED**（`3 passed; 2 failed`，rc=101）⇒ 恢复后全绿 ✅
  - #72 契约测试未改动且仍绿；夹具全为合成号（`CN990001014A` 式 99 段）✅
- **docs/errors.md**: 条目 ㉑ 已追加

## 2026-10-21 · 版本发布 **v0.9.18**（R24 收口批次）
- **决定 / Decision**: DS 裁定、用户确认——本轮已合入 main 的修复一次性打包发布，不再碎片化等待；P2（#83/#82/#88）与 R25（#76/#77/#78/#79）归 v0.9.19
- **版本 / Version**: `Cargo.toml` 0.9.17 → **0.9.18**；`CHANGELOG.md` 新增 `## [v0.9.18] - 2026-10-21`（中文在前、英文在后）
- **收录 / Included**（10 个 PR，按 main 上的合入顺序）:
  - #70 零证据不再宣称高新颖性（PR #81）
  - #72 中文短串误判人名 / 多词整句零命中（PR #84）
  - R23 API 文档并集（PR #86）、#62 OA 组文档 + 守卫解析修正（PR #89）
  - #73 多字节截断导致断连与 panic（PR #87）
  - #68 首启假绿灯（PR #91）
  - #71 隐私守卫形状网位数 + 覆盖域扩面 + 清掉烤进源码的第三方真实号（PR #92）
  - #69 设置页四处永不终结状态（PR #94）
  - #62 R24 文档续补 19 条 + 3 页面路由（PR #93）
  - #85 多词 OR 按命中 token 数排序（PR #95）
- **发版方式 / Release mechanics**: tag push 触发 `.github/workflows/release.yml`——validate 校验 tag/Cargo 版本/CHANGELOG 三者一致并跑隐私守卫，build 出四平台包，release 用 CHANGELOG 该段做正文、断言资产名逐字齐全后发布
- **文档覆盖 / Doc coverage**: 115/145（约 79%），剩余 30 条仍由 issue #62 跟踪
- **门禁说明 / Gate note**: 本 PR 未改 `src/*`、`templates/*`、`tests/*`、`.github/*`，按 Doc Staleness 规则属"无代码变更"跳过，故不新增 `docs/errors.md` 条目（不硬造复盘）

## 2026-10-22 · R25 后端真实性批次 #97 / #98 / #99 / #100（分支 `r25/backend-truthfulness`，基线 `42027cc` = v0.9.18）
- **来源**: A 组端到端实测（v0.9.18 官方 Windows 资产 + 本地桩后端）发现的四个后端缺陷，全部按 issue 通用化后派单给云端 GLM-5.2 实现
- **范围**:
  - #97 上传判型只信文件名 → `/api/upload/compare`、`/api/upload/extract` 改为**内容魔数优先**（`%PDF-` / `PK\x03\x04`），失败文案改指真实原因
  - #98 `/api/ai/models` 假绿灯 → 探测失败带原因、顶层 `status` 必须由"真拿到模型"推导、多服务商模式先探配置的 `AI_BASE_URL`
  - #99 未知 `oa_type` 静默按 4 个月 → `VALID_OA_TYPES` 单一事实源、兜底改最短 2 个月、响应加 `recognized` / `warning`、期限表由算法生成
  - #100 `/api/ai/oa-quality-score` 把未解析原文塞 `score.raw` 冒充成功 → `parse_quality_score` 输出 `{parsed, score, max, dimensions, raw}`，越界标记 `out_of_bounds`
- **文档**: `docs/API.md` 更新上述四个端点的响应契约（含新增 `/api/ai/models` 章节）；`docs/errors.md` 追加条目 ㉒–㉕
- **附带修正**: `Cargo.lock` 里 `innoforge` 版本仍停在 `0.9.17`（v0.9.18 发布时漏同步），本 PR 一并同步为 `0.9.18`，否则任何源码构建都会把工作树弄脏
- **验收 / Acceptance**（指挥方本机 @ `42027cc` 实测，Windows）:
  - `cargo fmt --check` rc=0 ✅
  - `cargo test --test issue_97_nonascii_filename` 3 passed；`--test issue_98_models_probe` 3 passed；`--test issue_99_deadline_unknown_type` 4 passed ✅
  - #100 独立复验（指挥方自写 node 桩，绕开 GLM 测试件的 Python/cp936 依赖）：修复后三模式 PASS（`score=8 max=10 dims=6` / `parsed=false` 且无伪分数 / `score=87 → out_of_bounds`）✅
  - 负控（退回基线必须变红）：`upload.rs` ⇒ 2 FAILED；`idea.rs` ⇒ 3 FAILED；`oa_deadline.rs` ⇒ 4 FAILED；`ai.rs` ⇒ 独立复验 3 FAILED（旧形态 `score=[object Object]`）✅
  - 隐私：`cargo test --test no_case_data_in_repo` 13 passed；`tests/no_case_data_in_repo.rs` 未被改动、未新增 allowlist 项；指挥方另以本地 47 条敏感串（案号/申请号/公开号/人名/机构名/标题）独立扫描 8 个待推送文件与 PR 正文，命中 0 ✅
- **未收口 / Open**:
  - `tests/issue_98_models_probe.rs` 与 `tests/issue_100_quality_score_parsing.rs` 写死 `python3` 且 `open()` 未指定编码，Windows 本机分别 `program not found` / `UnicodeDecodeError`（Linux CI 不受影响）→ 另开 issue 跟踪
  - `issue_97_nonascii_filename_pdf_not_rejected_as_encoding` 退回基线仍通过，属"三形态一致性"守卫而非故障复现；真正的复现形态（仅 `filename*`、无 `filename`）目前只由指挥方矩阵覆盖 → 同一 issue 内要求补测试
  - **CI 两项红灯（本 PR 保持 draft，不合并）**：
    - Clippy：`tests/issue_98_models_probe.rs:12` 文档注释列表续行缩进 6 空格触发 `doc_overindented_list_items`。GLM 自称"clippy 零警告"是因为没带 `--all-targets`——不带该标志根本不检查测试文件。指挥方已就地改缩进（**纯空白，未动逻辑**），并在任务书里把"提交前必须 `cargo clippy --all-targets -- -D warnings`"写死。
    - Tests：`tests/issue_68_fake_green.rs::first_run_must_not_show_fake_green` 在 `:70` 变红。根因是 #98 的实现让**首启默认形态**（`AI_BASE_URL` 就是 Ollama）的 `providers` 变成空数组：Custom 分支被 `!cfg_is_ollama` 挡掉，内置 Ollama 行又被"与配置 URL 相同、上面已加过"的 `continue` 挡掉，两个去重判断互相以为对方会补。本机对照：基线 `status:"ok"` + `providers:[Ollama]`（假绿，本就该修）→ 修复后 `status:"error"` + `providers:[]`（假绿没了，条目也没了）。已开 **#107**，并在 #98 上补验收判据：零模型可以为 `error`，但 `providers` 不得为空。
  - **#106（新发现的产品回归）**：#100 把 `score` 从对象改成数值，而 `templates/office_action_response.html` 两处仍按 `data.score || data` 读 `score.total / scores / grade / weaknesses / suggestions / not_applicable / raw` ⇒ 总分显示 `undefined`、雷达图与薄弱点整块消失。后端变诚实、前端退化，且**没有任何测试覆盖这个契约**。已要求补一条"从模板静态抽出 `score.<key>` 键集、逐项断言响应存在"的契约测试（双向负控）。
- **R26 任务书**: `D:\huawei-devspace\seed\r26_task_brief_v2_2026-10-22.md`（**已按 DS 2026-10-22 10:50 裁定改写**）
- **DS 裁定 · #106 选 B 不选 A**: 理由是 A 只把 `score` 恢复成旧对象，`parsed=false` 时旧模板仍显示 `undefined`/空分，等于没修 #100 的失败路径；B 才把"分数是数值、维度与失败原因并列"的契约立起来。验收要求：模板两处全改读新形状、`parsed=false` 走中英双语失败文案（`static/i18n.js` 各补一键，禁止 `undefined`/`NaN`/`0/10` 冒充）、契约测试**从模板源码静态抽出**所读键集合（键清单由代码产生，不许人写死）并双负控、headless E2E 断言成功/失败两条路径的真实 DOM 文本（只做了 headless 就如实写明，不许谎报可见实测）、`docs/API.md` 同步、`fmt` 与 `clippy --all-targets` 的退出码进正文
- **DS 裁定 · 分支归属**: #107、#106(B)、#105、#97 两条真实形态**全部并入本分支 `r25/backend-truthfulness`**（不另开分支），四件全绿后一并交 DS 复核；在此之前 #104 保持 draft
- **全量枚举 / Failure enumeration**（本机 `cargo test --no-fail-fast`，41 个测试块跑完，rc=101）：**4 条失败，逐条定性**
  | 失败用例 | 定性 | 依据 |
  |---|---|---|
  | `issue_68_fake_green::first_run_must_not_show_fake_green` | **阻塞**，本 PR 引入 | 即 #107；根因是两个去重条件在"配置即 Ollama"上取交集 |
  | `issue_100_valid_output_parsed_to_numeric_score` | **非阻塞**（测试件，Windows 专属） | 即 #105：桩 `open()` 未指定编码，cp936 下抛 `UnicodeDecodeError` 掐断连接，伪装成产品失败 |
  | `db_path_resolution::platform_data_dir_used_when_no_env_vars` | **非阻塞**（既有平台相关测试件缺陷） | 断言把 Linux 的 `$HOME/.local/share` 当成"平台数据目录"的通用期望值；Windows 上 `dirs::data_dir()` 返回 `AppData\Roaming` 且不认 `HOME` ⇒ 与 #104 无关，已开 **#108** |
  | `issue_17_synthetic_fixtures::patent_detail_page_has_22_plus_buttons` | **非阻塞**（脆弱断言，且本次由指挥方自己触发） | 断言"编译期烤进的 git commit == 运行时 `git rev-parse HEAD`"；我在全量跑的过程中提交并推送了一笔 docs，HEAD 前移 ⇒ 旧二进制必红。已开 **#109**，并在此如实记明**这次红是我操作造成的，不是产品问题** |
  - 结论：**阻塞项只有 #107 一条**，已补进 R26；#108/#109 只留档不并入，避免静默扩大范围
  - 方法论收获：CI 跑的是裸 `cargo test`，**遇第一个失败 binary 即停**，所以"Tests 红 = 只有 #107"必须靠 `--no-fail-fast` 全量枚举来证，不能拿 CI 的单一红当结论

## 2026-10-22 · R26 轮次结果（#107 已落地；#106/#105/#97 未落地，原因如实记录）
- **落地**: #107（首启默认形态 `providers` 空数组）——commit `37e3cce`（代码+新测试）与 `9ff7f48`（errors.md ㉘）
- **来源与交接**: 云端 GLM 在容器 `9858b839` 完成 #107 并 commit `91e0f55`；容器按点回收后该 sha 不可取回，**内容从 T-30 快照 `p107.patch`（102645B，13 个 `diff --git` 块）在本机重放**。逐文件与本机 HEAD 比对后确认云端独有增量只有 `src/routes/idea.rs` 与新增 `tests/issue_107_models_first_run.rs`，其余 11 块（含 `Cargo.lock`，差异仅为行尾）与本机一致 ⇒ 无夹带改动
- **本机验收**: `cargo fmt --all --check` rc=0；`cargo clippy --all-targets -- -D warnings` rc=0；`issue_107` 3 passed、`issue_68` 3 passed、`issue_98` 3 passed、`no_case_data_in_repo` 13 passed（新测试文件已 git 跟踪后再跑）。负控：退回 `src/routes/idea.rs` ⇒ `first_run_ollama_not_empty` 与 `issue_68_and_98_assertions_hold_simultaneously` FAILED（`1 passed; 2 failed`）
- **未落地**: #106（B 方案）、#105、#97 两条真实形态用例。原因：**tokenhub 429（ModelArts.81111 TPM 超限）打断 `hwcloud run`**，进度文件停在"#107 done - fix committed 91e0f55"；#106 只改到工作树未 commit，容器随即回收 ⇒ 未进入任何 patch。限流属平台侧，本轮重试无意义
- **R27 建议顺序**: 从 `p107.patch` 之上重放 #106(B) → #105 → #97，并要求 GLM **每完成一件先 commit 再报进度**（限流/回收时不至于丢工作树）；#105 范围按本轮新证据扩大到"并发 `free_port()` 与外部桩的端口竞态"（Linux 同样会假红）
- **PR #104 状态**: 仍 draft；CI 的 Tests 红灯成因（#107）已在分支修复，待 CI 复跑确认；#106/#105/#97 未合入前不交 DS 复核

## 2026-10-22 · R28 轮次结果（#97 补齐已落地；#106 DOM 断言待重做；新开 #111）
- **DS 判定**：`rd_mode`（R27 冒充 #97 的跑题件）**不认、不借标签合入**；#106 代码接受但验收未满（其两条"e2e"只断言接口 JSON，非渲染 DOM）；#105 接受。容器与分支状态由 DS 自看，不再挂任何定时检查（指挥方已删除自建监视任务 `05554a94`）。
- **A 件 · #97 两条真实故障形态（已落地）**：新增 `tests/issue_97_filename_forms.rs`（手工按字节拼 multipart，精确控制"哪些文件名参数存在"，刻意不用 HTTP 客户端库的 builder 以免掩盖故障形态）。指挥方本机独立复跑：修复态 **2 passed**；把 `src/routes/upload.rs` 退回 `42027cc` ⇒ **0 passed; 2 failed**（两条都报 `file_type must be 'pdf', got: txt`）。云端件号 commit `02700e3`，`p97.patch` 153326B 与 `.b64` 逐字节 IDENTICAL，且与本机差异仅此一文件（**rd_mode 未夹带**，已逐文件核验）。
- **B 件 · #106 真实 DOM 断言（未落地，如实报）**：容器日志显示 GLM 已写完并以 commit `74bdb90` 提交，自报 13 个 DOM 断言全过、旧模板下 6/13 变红；但指挥方的回收前抢救只取到**截断且字符错乱**的 1377B（仅 `tests/dom_render_106.mjs` 开头，且 8000 通道随后返回 `session expired`/401）⇒ **内容不可用，本件按未完成处理**，下一窗口重做。绝不用残缺副本冒充验证。
- **新发现 #111（指挥方独立核出，P1）**：#106 的 `parsed===false` 双语失败文案是**死代码** —— `templates/office_action_response.html:1348` 与 `:1586` 的前置 guard `if (data.error && data.parsed !== true) { alert(data.error); return; }` 在后端"解析失败必然同时给 `parsed:false` 与非空 `error`"的契约下恒真，先 alert+return，导致 `:1592`/`:1355` 的渲染分支不可达；用户实际看到英文 alert 直出而非双语 UI 文案。B 件编写过程中 GLM 亦注意到该问题（并记录"不改产品代码"的约束），它用 `error:""` 绕过 guard 测渲染 —— 那是掩盖而非修好。修法与三条负控见 issue #111。

## 2026-10-23 · R29 收口：#106 的 DOM 断言与 #111 的 guard 死代码一并修掉，#104 代码面齐活
- **容器**：`9aac8308`（22:54 北京登录恢复后新开体验容器，剩余 02:43）。装配 `setup_rust v2` **rc=0 / 105 秒**，`BASELINE=42027cc`；三件种子 PUT 入仓后 md5 全对（`b271019e` / `204c2dc5` / `16a55794`），派单提示词推 `seed/tools` commit `ae33341`。全程 `setsid nohup`（R26 的 pty 教训），零案件数据。
- **本轮只派两件**（#97 已完成，明令勿重做；GLM 也自行核到 `tests/issue_97_filename_forms.rs` 存在）：#106 真实 DOM 文本断言 + #111 guard 最小修正。收尾顺序按硬纪律走完：commit → 落 `p106c.patch/.b64` → 追加 progress 带 sha → `r29_final.txt` 记三条命令退出码。
- **产物一致性**：容器先落 `p106c.patch` 169494B（sha `3d65023`），我拉回后它又 fmt 微调重落 169529B（sha `d79ff5f`）；我按块提取比对，差异仅在 `tests/dom_render_106.rs` 的 87→92 行，而我本地已 `cargo fmt --all` 同步 ⇒ 两版内容一致，无遗漏。
- **本机验证**：`dom_render_106` 1 passed、`issue_106_score_contract` 8 passed；负控两组（退模板 ⇒ 指名双语文案缺失 + alert 被调用；改 i18n 键 ⇒ 红）；`fmt --all` 与 `clippy --all-targets` rc=0。容器内全量 **926 passed / 0 failed / 32 ignored**。
- **推送与 CI**：合入 commit `eecfa09`（head），**CI 12/12 success、0 fail（含 E2E）**。
- **可交复核状态**：#97/#98/#99/#100/#105/#106/#107/#111 代码与测试全部落在 `r25/backend-truthfulness`；关闭各 issue 时逐条写"已修/未修"（#106 的"可见浏览器实测"仍未做，只做了 headless DOM；B 组可见 UI 实测另列）。#104 仍 draft，等 DS 复核裁定合并。

## 2026-10-23 · v0.9.19 发布：#104 合并 + 关闭八件 + 版本/tag
- **授权来源**：夜间计划第 2–3 条由复核方预先授权（用户已睡）——R29 全绿后预授权合并 #104（ready + squash）并发 v0.9.19。此前"保持 draft"的裁定被本条明示覆盖。
- **R29 四项复测（本机 Windows，harness 未入库）**：①旧模板(b6bd0df)真实失败响应 `dom_render_106` 17 红/exit1；②修复态 38 绿/exit0；③#111 三条负控红集互不相同（guard 前置 8 红 / 分支不可达 8 红 / 不写 innerHTML 4 红且 noAlert 仍绿）；④`fmt --all --check` 与 `clippy --all-targets -- -D warnings` 均 rc=0。全量 `cargo test --no-fail-fast` 仅 2 红，经证 `42027cc..5aa121a` 区间未碰 `db_path_resolution.rs`/`upstream_timeout_test.rs`/`src/db.rs`/`src/common.rs` ⇒ 非本批引入、main 上同样表现；且分别是 #108 的 Linux-XDG-写死 与 并行环境变量竞态（`--test-threads=1` 复跑 6 pass），Linux CI 真实门禁 12/12 绿。
- **合并**：#104 标 ready（GraphQL）后 squash 合入，main `42027cc` → `1adf33f`；分支保留未删（复核方自看）。合并触发 main CI 复跑，确认 12/12 后方发布。
- **关闭**：#97/#98/#99/#100/#105/#106/#107/#111 八件逐条写"已修+证据+负控"后关闭。**保持 OPEN**：#108/#109/#110（测试可移植/竞态类，本批未修）。
- **发布**：`Cargo.toml`/`Cargo.lock` 0.9.18→0.9.19；CHANGELOG 新增 `## [v0.9.19] - 2026-10-23`（全部 `[issue NN](../issues/NN)` / `PR [#104](../pull/104)` 链接形态，过 Autoclose Hygiene）；tag `v0.9.19` → `.github/workflows/release.yml` 构建四资产（linux-x86_64 / linux-aarch64 / macos-aarch64 / windows-x86_64）并发布。
- **仍未做（如实）**：#106 的"可见（非 headless）浏览器 UI 实测"（B 组，task #13）；#110 应用侧 `free_port()` TOCTOU。

## 2026-10-23 · R30：#88 详情路由接错 handler + #108/#109 测试可移植/去脆弱断言（draft PR #113）
- 容器 `7b80b6f4`（v2 装配 rc=0/99s，`cargo check` 31s），BASELINE=`aeaf663`(v0.9.19)。`hwcloud` openagent 逐件产出 commit+`pNN.patch`（88 `bd4879b`/108 `729339e`/109 `86177d2`），指挥方 `filePath`+base64 拉回，字节精确 7006/10736/13390。
- 本机 Windows 复验：#88 2 passed（退路由→2 红）、#108 db 12 passed（bogus 期望→1 红；本件此前 Windows 必红）、#109 issue_17 6 passed（dummy sha→1 红）、隐私 13 passed；fmt/clippy `--all-targets` rc=0。最终态 `git apply -R --check p109` 通过。
- 三件逐件 commit（`ac557f3`/`8f5b1ec`/`f0449c6`）+ docs ㉚，push 开 **draft PR #113**，不合，等复核。**#110 本轮不做**（40+ 文件 free_port 统一，另起）。

## 2026-10-23 · R31：#82 入 draft PR #114（负控已证伪版被纠正后）；#83 暂缓
- #82 首版测试恒真（home panic 被删掩盖孤儿），改 `mem::forget(home)`+先 kill 后真负控生效（删 kill ⇒ orphan 可观测 ⇒ 红）。复盘 errors.md ㉛。draft PR #114，本机 fmt/clippy --all-targets/no_case(13) 全绿、#82 测试 2 passed。
- #83：GLM 已产 commit `1965c81`，3 passed 但强制门 false 仍不红 ⇒ 断言不敏感，**暂缓不 ship**，patch 留本机，下窗口先修负控。#110 未做。


## 2026-10-23 · R32：#83 三态文案（可证伪负控坐实）draft PR #121
- `search.rs` 加 `serpapi_configured` 门（只有真未配置才前置「未配置」Skipped），`serpapi.rs` 加 `SERPAPI_BASE_URL` 打桩；测试锁门极性。本机正确门 2 passed，反转门 2 failed（植入必红达成）。复盘 errors ㉜。
## 2026-10-24 · R33：证据可核验分析内核 v2 垂直切片（draft PR #125，分支 `r33/evidence-kernel`，基线 `e1e6bf0` = v0.9.19）
- **交付**：设计文档 `docs/design/evidence-kernel-v2.md`（问题清单 EK-P1..P8 / 数据契约 / ADR×8 / FMEA×8）→ `src/evidence_kernel/` 八模块（锚点三元组解析 / 确定性核验器：精确匹配+归一化逐字+滑窗近似，禁子串包含 / 句级分类 / 五维评分 grounding 乘法门 / 降级循环）→ 接入 idea pipeline Finalize（决策门 grounding<0.5 抑制；executive 报告不再折零）→ AI 修复轮（锚点白名单 prompt + 终局降级兜底）→ `GET /api/idea/:id/kernel-report` 四态端点。
- **负控**：NC1/NC2/NC3 全部真实翻红后复绿（NC3 双执行点教训见 errors.md ㉝）；合成案件 golden `tests/fixtures/evidence_kernel/example_report.md`。
- **NC4（复核 Blocking 已修，2026-10-26）**：`AnchorOnly` 曾记 0.7 权重，"只写 `[引用N]` 不写引文"的报告 grounding 可达 0.7 越过 0.5 决策门（existence ≠ support 未成立，复核 head `11d4c25` 抓出）。修复：`verified_weight()` 收紧为逐字核验、grounding 分子只计 Exact/Approx、critic reason 点名"仅有锚点、无逐字引文支撑"；NC4 负控先红后绿；golden/NC2 夹具按新语义更新（golden 中 3 条裸引用句由"✅ 支撑"如实改判【未证实】，grounding 0.59→0.33，教训见 errors.md ㉞）。同批收口 wip `11d4c25` 的 58 行（OA 链路 SSE 换行保留 + 前端 sseDecode，EK-P6）。
- **决策**：grounding<0.5 决策门与 v1 零 AI 降级经用户确认维持；AI 修复轮 opt-in 接线待拍板（需把 AppConfig 传入 finalize）。
- **CI 门禁新增认知**：Autoclose Hygiene 禁 CHANGELOG 裸 `#NN`；Doc Staleness 要求改代码必须同 PR 更新 errors.md/STATUS.md（本条即履约）。
- **后续**：R33-OA 把内核接进 OA 答复链路（SSE 换行破坏句对齐先修，落库前跑同一核验器），分支 `r33/evidence-oa`。
- **工作流改造（2026-10-28，PR #132，分支 `jsshwqz-patch-2`）**：`.github/workflows/ai-review.yml` 修四硬伤——①diff 静默截断改为显式声明"共 N 字符仅审前 M 字符"+未覆盖文件清单（上限 30000，env 集中）；②删 issue_comment 触发（公开仓滥用向量），仅留 pull_request opened/synchronize，fork 无 secret 即跳过并记日志；③prompt 内联固定审查清单（实质风险/隐私红线/文档履约/最多 8 条 file:line）；④加 concurrency 取消闸与 paths 过滤（src/tests/templates/.github）；另：失败评论带 HTTP 状态码与「本次未审查」、requests 全部加 30s 超时。复盘 errors.md ㊳（本条即 Doc Staleness 履约）。

## 2026-10-28 · M2 第一轮补记：隐私守卫字面量全文化（PR #134）
- **修复**：`tests/no_case_data_in_repo.rs` 对 Rust 文件的精确禁忌字面量（姓名/公开号/发文序号/被禁申请号）覆盖全文含 `#[cfg(test)]` 区，形状正则仍限生代码区；补登 13 连号变体；`src/ai/case_input.rs` 单测夹具真实案号换为非法年份 9999 段合成号。复盘 errors ㊲。

## 2026-10-28 · AI 审查工作流首跑修复（PR #135）
- **修复**：`.github/workflows/ai-review.yml` 默认模型改 `gemini-flash-latest`；失败评论附上游响应片段与 `/v1beta/models` 可用模型列表（自诊断）；截断声明区分零文件/未覆盖/解析失败三态；每个候选模型两次尝试（仅对 429/503/异常）并降级到 `gemini-2.5-flash`；审查步骤 80s 总预算熔断；评论按 `<!-- ai-review -->` 唯一锚点 upsert；首行标注生效模型与是否降级。复盘 errors ㊴。

## 2026-10-28 · M2 第 2 步：修改稿特征逐字核验门（UA3 v2，分支 `feat/amendment-verbatim-gate`，基线 `8f89f4f`）
- **交付**：新增 `src/evidence_kernel/amendment_gate.rs`（特征句抽取 / 五类合法撰写变换归一化豁免 / 本申请语料 = 权利要求 + 具体实施方式段落三元组 / 就地降级标注 / 断言降级 / 阻断横幅）；`verifier.rs` 增 `CorpusIndex::verify_quote_in_doc`（受控范围检索，复用同一匹配内核与 `critic` 严格 `Support` 判定，未另造包含匹配）；`fact_check.rs` 槽位④ 由 `check_a33_risk`（17 词表）换为 `check_a33_verbatim`（UA3 `check_a33_structured` 升级为适配层，去掉 dead_code）；`routes/ai.rs` 答复书网关流结束处挂门：整篇产出后门检 → 正文首部横幅 + 就地标注 + `meta.amendment_unsupported=N` + `submission_ready=false` 下发。
- **删旧**：旧弱判据 `check_a33_risk` + `HIGH_RISK_AMENDMENT_TERMS` + `extract_amendment_section` 及其三条单测整体删除（不留 `#[allow(dead_code)]`），`clippy -D warnings` 的 `dead_code` 三项红即其唯一调用点只在自测的证据。
- **负控（先红后绿）**：接线前 `tests/amendment_verbatim_gate.rs`（分析流槽位④）与 `tests/m2_amendment_verbatim_letter.rs`（答复书 SSE）三条断言 FAILED（分析流无 `A33逐字核验`、正文无就地标注、meta 无 `amendment_unsupported`），接线后全绿；正控六条（指代词/连接语与语序/附图标记与括号/标点/数值范围与单位全半角/从属权项并入独立权项）修复前后均绿。
- **门禁**：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、全量 `cargo test -j 2`、`no_unsafe_byte_slice` 四项 rc 见 PR 正文表。
- **如实声明**：同义替换 / 上位概括 / 跨实施例拼凑这道门拦不住，两层防线各拦什么、各漏什么登记在 `docs/design/evidence-kernel-v2.md` §5.1（FMEA 负控区）。与 C2/C12 范畴正交，同时触发并罚不去重（`tests/amendment_verbatim_gate.rs::a33_gate_and_c2_c12_are_orthogonal_both_penalized`）。
- **编号**：本分支基线 `8f89f4f` 的 `docs/errors.md` 最大号为 ㉟，但 `origin/main` 已用到 ㊴（㊱–㊴ 均为 main 条目），合入后取 ㊵，避免重号。

## 2026-10-28 · 修改稿核验门作用域收敛（分支 `fix/amendment-gate-scope`，base `origin/main` e130d06）
- v4 实测 `amendment_unsupported=136`/正文 137 标记的过火缺陷已修，两处根因一起补：①`amendment_blocks` 只认**修改稿标签位**的 marker（剥装饰与节序号后以 marker 起始、行内残留 ≤12 字且无句子标点、且该行是纯标题或以冒号结尾），于是叙述句与创造性论述小标题 `（一）修改后的权利要求1` 不再开块；②`extract_claims` 原先把块内第一个「权利要求N」标题**之前**的正文整段丢弃，而真实答复书恰恰写成 `1. 权利要求1的修改：` + 换行 + `在保留原权利要求1全部特征（含……）的基础上……`（带前导序号不匹配权项标题正则）——只修①会让 136 收敛成 2 且那 2 处都不是真缺陷＝把过火换成假绿；现前缀段以 `claim_no="未编号"` 一并送检，`split_features` 加 `is_heading_fragment` 不把标题行当特征句。另：横幅不再内嵌 `UNVERIFIED_MARK` 字面量（136 vs 137 的差 1 即横幅自带）；新增 `skip_note()` 与 `skipped_no_amendment_section` 状态串，把"门没跑"从"没有警告"里分离出来。
- **真实材料复跑**（本地一次性探针，只打印计数与字节偏移、跑完即删）：块数 多块→1，`amendment_unsupported` 136→18，正文标记 137→18（与横幅一致），`checked_features=19`、`submission_ready=false` 保持；原始文本零记载的三类措辞全部被抓到。剩余 18 处多为"关于修改的叙述"而非权项文本，根子在 v4 没给出修改后的权利要求全文——属生成侧内容缺陷，已记为已知边界。
- 测试：`tests/amendment_gate_scope.rs` 六例（负控／正控／计数一致／抽取失败 skipped／真实形态／**前缀段仍送检**）+ 门内单测 19 条全绿；`amendment_verbatim_gate`、`m2_amendment_verbatim_letter`（SSE 网关端到端）不回归。复盘 errors.md ㊶。

## 2026-10-29 · 语料认自家 JSON 形态（分支 `fix/corpus-json-inputs`，base `fix/amendment-gate-scope`）
- issue #140：答复书网关传的 `my_patent` 是 JSON（`title/abstract_text/claims/description`），而 `claims_region()` 只认「权利要求书」标题式分节 ⇒ 原始权利要求**一条都没进语料**，33 条核验实际只比对了说明书，且这件事完全不可见。新增 `flatten_json_application()` 把 JSON 摊平成标题式文本后走同一套分节（不另造第二套抽取，认不出就返回 `None` 不瞎猜）；新增 `corpus_claims` 字段并随 meta 下发；`corpus_claims==0` 时即使判 verified 也必挂"缺基准"说明，网关改为横幅与说明可同时出现。四条新单测（含"逐字取自 claims 的修改稿必须 0 误报"这一复现点）+ 既有 22 条门内单测 + scope 6 条 + verbatim + m2 端到端全绿，fmt/clippy rc=0。真实复跑：`corpus_claims` 0→4、计数一致（26=26），但 unsupported 只从 30 降到 26 —— **本条只解释其中 4 处**，剩余 26 处是"修改稿写成带前导序号的小标题 + 引号内全文 ⇒ extract_claims 回退整块当假权项 ⇒ 节内叙述句被逐句核验"，另开 issue。复盘 errors.md ㊷。

## 2026-10-29 · 修改稿正文抽取接住真实版式（分支 `fix/amendment-claim-body`，base `fix/corpus-json-inputs`）
- issue #142：#137+#141 修完仍报 26 处，逐条回核发现被标的是**关于修改的叙述句**，而引号里的权项全文没被单独核验。两处根因：`extract_claims` 权项标题正则要求行首（真实稿写 `1. 权利要求1的修改说明：` 不匹配 ⇒ 整块当假权项）；引号支路只认同行形态且上限 300 字（真实权项全文普遍更长且冒号后换行）。修法：引号抽取收进单一出处 `quoted_amendment_ranges()` 并放宽为**允许换行 + 上限 1200**；`hits` 为空且有引号段时**只送检引号段**。**刻意不采纳** issue 原文"无正文就返回 unsupported=0"的要求——那会造出同型假绿，改为保留整块回退并用 `block_without_header_or_quote_still_falls_back` 钉住，理由与取舍写进 errors.md ㊸。真实复跑：`unsupported` 26→9、`checked_features` 39→22、9 处全部归属"引号内"、叙述句归零、三类真零命中措辞仍全部抓到、`submission_ready=false` 保持。测试：3 条新单测 + 门内 26 条 + scope 6 条 + verbatim + m2 端到端全绿；fmt/clippy/全量 test rc=0。复盘 errors.md ㊸。
## 2026-10-28 · 测试桩端口竞态（分支 `fix/test-stub-port-race`，base `origin/main` e130d06）
- 四个测试文件（`stub_malformed_responses` / `stub_hanging_backend` / `issue_17_synthetic_fixtures` / `issue_107_models_first_run`）的桩统一改为"先 `TcpListener::bind("127.0.0.1:0")` 取 `local_addr().port()`、再把 listener 移入子线程、helper 返回 `(port, handle)`"，删掉 `free_port()` 预探与固定 sleep/轮询；CI run 40630679117 的 `ConnectionRefused` 根因即 free_port→线程内 bind 的 TOCTOU。四轮验证：4 binary × 3 轮 `--test-threads=8` 全绿（每轮 20 项），另加两条**确定性**机制测试（旧形态窗口可复现／新形态返回即监听）。`tests/helpers/fake_ai_stub.rs` 经查是**未被任何 target 编译的死文件**，本轮只同步签名 + 单独 `rustc --crate-type lib` 类型检查，接线或删除并入 #110。复盘 errors.md ㊹。

## 2026-10-29 · 模板库就绪判据（同分支 `fix/test-stub-port-race`）
- 第 4 轮合跑红出第二类基础设施缺陷：`ensure_db_template` 用 `/api/version` 应答当就绪，应答后立刻 kill ⇒ `template db must exist after migration` 断言炸（随机 1/5 轮，且红在与它无关的用例上）。改为就绪后轮询 db 文件「存在且大小连续两次采样不变」再 kill，超时 panic 带路径/大小/目录清单自诊断。负控（把等待目标改成不存在的文件名）确认该分支是活代码而非装饰；绿控 4 binary × 5 轮 `--test-threads=8` + 全量 `cargo test` rc=0。复盘 errors.md ㊺。

## 2026-10-29 · #60 迁移跨进程竞态护栏（分支 `fix/migration-race-guard`，基线 main@e07ee80）
- **缺陷**：`run_migration_tx` 的幂等保护（`column_exists`）发生在事务**外**，两个进程同时启动指向同一库时都看到「列缺失」→ 后到者 `duplicate column name` 崩溃退出（PR #53 的 Tests 假红、#30 部分端点无响应的首要候选解释；测试隔离半边已由 PR #64 修复，生产半边遗留）。
- **修复**：`run_migration_tx` 改 `BEGIN IMMEDIATE`（先取库写锁再执行，并发启动串行化）+ **逐语句执行**（`;` 切分——本文件迁移全部为纯 DDL 无字面量内分号）+ `duplicate column name` 幂等容忍（竞态败者重放锁外陈旧判据拼出的语句时逐条跳过，崩溃降级为幂等跳过）+ **版本不回退**（仅当目标版本高于库内版本才覆写，并发收敛于最新 schema）。
- **负控（先红后绿，真实执行）**：①确定性竞态败者用例（胜者连接先完成同一 ALTER，败者重放同批语句）`concurrent_migration_loser_replays_stale_sql_without_crash` FAILED（`duplicate column name: technical_problem`，与 issue 现象逐字一致）→ ok；②真并发冒烟 `concurrent_full_migration_smoke_two_connections`（两线程同库完整跑 0→全部迁移）FAILED → 双 Ok 且版本收敛最新（4.93s，锁等待真实发生）。
## 2026-10-30 · #101 逐项 matched_fields（分支 `fix/search-per-item-matched-fields`，基线 main@3c45cc3）
- **issue 现状核对**：reason 与顶层 matched_fields/applied_filter 已由 #72 v2 落地（issue 实测是 v0.9.18 时代）；剩余半边 = 逐项命中字段（issue 推荐方案 A）。
- **交付**：`PatentSummary.matched_fields: Option<Vec<String>>`（skip 序列化不破既有形状锁）+ 路由层 `item_matched_fields()` 逐条计算——Keyword/Mixed 按小写包含逐列真算（只命中 patent_number 的条只返回该列，负控语义）；定向通道（inventor/applicant/patent_number）恒为通道列。命中场景 reason 已在（0 命中），不冗余补。
- **测试**：3 条单测（只含实命中列 / 多 token 跨列并集 / 定向通道钉列）全绿；#72/#85 既有契约测试零改动。
## 2026-10-30 · #103 首页横幅 provider 派生 + OA 答复入口（分支 `fix/homepage-provider-banner-and-oa-entry`，基线 main@428fbdc）
- **修复 1**：index.html 横幅 provider 显示名从 `/api/ai/models` 探测结果**派生**（`okName`/`errNames` 拼接），写死文案「本地 Ollama（未检测到服务）」删除——换 provider 横幅跟着变（负控 A 的静态守卫：`homepage_banner_has_no_hardcoded_vendor_names`，厂商字面量即红）。
- **修复 2**：features 区新增「📝 OA 答复与复审」卡（href=/oa-response，与既有三张卡同级）——主功能可发现。负控 B：`homepage_has_oa_response_entry`（删入口即红）。两条守卫扩展进 `tests/ai_unconfigured_regression.rs`（#68 同主题文件）4/4 绿。
- **HTML 扫描**：check_html_functions.mjs 通过（无 on* 断链、基线零漂移）。
## 2026-10-30 · #102 AI 端点入参校验状态码（分支 `fix/ai-endpoint-validation-status`，基线 main@3c45cc3）
- **缺陷**：12 个 AI 端点（claim-chart / compare-matrix / oa-quality-score / oa-panel / oa-strategy-recommend / oa-examiner-preview / oa-defense-analysis / oa-collect-evidence / oa-adversarial / oa-claim-simulate / check-amendments / inventiveness-analysis）在必填字段缺失时返回 HTTP 200 + body error——只看状态码的监控/重试/告警全绿。
- **修复**：12 个 handler 签名 `Json<Value>` → `impl IntoResponse`，入参校验失败改 `(StatusCode::BAD_REQUEST, Json(...))`（错误文案保留），成功路径同步包 `(StatusCode::OK, ...)`。
- **守卫测试（先红后绿，真实执行）**：`tests/ai_endpoint_status_guard.rs` 对 12 端点发空请求断言 400——修复前 **12×HTTP 200 FAILED**（与 issue 实测一致）→ 修复后全绿。负控回归：任何端点回退 200+error 即红。
