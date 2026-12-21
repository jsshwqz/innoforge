# InnoForge 高频跨模块避坑活索引（Top-15 Active Anti-Pitfall Index）

> **三层防再犯机制（`AGENTS.md` §四）**：
> 1. **第一层（机器拦截，首选）**：凡能用测试或静态守卫拦住的坑，必须转化为 `tests/` 负面单测或 CI 守卫；
> 2. **第二层（就近撞脸）**：模块专属致命禁区直接写入目标 `.rs` 文件顶部 3 行 `//!` 契约注释；
> 3. **第三层（本文件极简活索引）**：严格保留 **Top-15 高频跨模块避坑索引**（供 `src/context.rs` 自动注入尾部 35 行与开工速查）；历史 #1~#79 归档至 [`docs/archive/errors-history-1-79.md`](archive/errors-history-1-79.md)，`v0.9.98` 迁出已机器守卫的旧条目至 [`docs/archive/errors-archived-v0.9.98.md`](archive/errors-archived-v0.9.98.md)。

---

## Top-15 跨模块高频避坑铁律

### 1. [2026-11-21] PDF 专利附图假提取陷阱（`c0d8fdd` / PR #243）：严禁整本 PDF 全页转图或套 iframe 冒充附图
- **现象与根因**：部分中国专利在 Google Patents HTML 中不提供预切片 PNG，仅提供官方 `pdf_url`。旧代码一方面把 `!pdf_url.is_empty()` 误判为已有附图跳过提取，另一方面在 `patent_detail.html` 用 `<iframe src="...pdf">` 顶替图纸页签，或将整本 PDF 封面/权要/文字页全转成图片充数。
- **防再犯铁律**：① 专利附图统一由 `src/pdf_drawings.rs` 从 PDF 内部真实提取嵌入图像对象（按尺寸/面积/长宽比过滤条形码与小印章，跳过封面/权要/纯文字页）；扫描件仅提取末尾 `说明书附图` 页附图区；② 「查看原版 PDF」只能作为独立辅助按钮；③ 由 `anti_cheat_pdf_drawing_extractor_excludes_text_pages_and_stamps` 强制守卫。

### 2. [2026-11-21] OCR 通道“两张皮”陷阱（`src/routes/upload.rs` vs `src/ai/extraction.rs`）
- **现象与根因**：`upload.rs` 已接入可配置的 `Umi-OCR`（`UMI_OCR_BASE_URL`），但 `src/ai/extraction.rs` 仍硬编码调 `pdftoppm + tesseract`，导致无 poppler/tesseract 的 Windows 环境扫描件提取失败。
- **防再犯铁律**：全仓任何 PDF/图片 OCR 回退必须优先复用 `crate::routes::extract_pdf_text_umi_ocr_with_base_url`（默认 `http://127.0.0.1:1224`），仅在不可达时回退 `pdftoppm + tesseract`。

### 3. [2026-11-21] 证据门禁“只打 `tracing::warn!` 不阻断”假闭环陷阱（`src/pipeline/steps/finalize.rs`）
- **现象与根因**：`fact_check_rejected` 或 `should_suppress_decision(&kernel_report)` 命中时，旧代码仅打 `warn!` 日志，未清空 `ctx.decision` 也未注入阻断声明。
- **防再犯铁律**：任何核验/风控/超范围修改门禁或 `MarketLandscapeSurvey`/`InsufficientEvidence` 意图命中时，必须产生实质状态阻断（清空 `ctx.decision = None`、抑制申请建议并置顶阻断/分流声明）。

### 4. [2026-11-21] 核心业务文本硬编码裸截断陷阱（`src/ai/patent.rs` / `src/routes/ai.rs` / `upload.rs`）
- **现象与根因**：对送入 AI 的权利要求书或对比专利直接调 `truncate_for_ai(..., 2000/4000)` 或 `.slice(0, N)`，导致从属权利要求与末尾核心实施例静默丢失。
- **防再犯铁律**：凡涉及专利文本送入 AI，一律走 `crate::ai::patent::structured_patent_excerpt`（保留全部权利要求 + 说明书按相关性选段并附完整性提示），严禁对权利要求或上传全文静默硬截断。

### 5. [2026-11-07] 审查基准权利要求（`current_claims`）半接线陷阱（#72）
- **现象与根因**：复审案件中 `current_claims` 只接了修改超范围核验门，未接入 Stage A 生成管线，导致复审前新增的核心区别特征被静默丢弃。
- **防再犯铁律**：新字段接入必须枚举全链路所有消费点；优先使用 `resolve_claims_under_review`；特征被丢弃时必须在产物内显式提示，严禁静默缺失。

### 6. [2026-11-05] 前端控件与后端在线路径“假接线”陷阱（#69 / #70）
- **现象与根因**：前端传了 `sort_by` / `page_size` 或选择了 `custom` 模型网关，但后端在线检索或单源探测分支写死忽略/硬拦截。
- **防再犯铁律**：每接一个前端控件或配置项，必须配一条「改变该入参 → 出参/上游请求真实改变」的语义测试，禁止只测静态路由形状。

### 7. [2026-11-04] 中文无空格长查询相关性门禁误杀陷阱（#66）
- **现象与根因**：中文长句无空格，`split_whitespace()` 词级匹配得 0 分，且「一种/包括/装置」等模板词稀释 bigram 分母导致结果被门禁清零。
- **防再犯铁律**：中文查询必须经 `extract_query_words` 剥离套话停用词并抽取 2~4 字核心技术词；放宽召回判据时必须保留 0 命中无关噪声被拦截的负面单测。

### 8. [2026-11-08] 外联/探活 HTTP 客户端无 `connect_timeout` 悬挂陷阱（#55 / #74 / #76）
- **现象与根因**：裸 `reqwest::Client::new()` 或未设 `connect_timeout` 的客户端在死端口或代理异常时悬挂数分钟；异步路由内调 `reqwest::blocking` 会触发 panic。
- **防再犯铁律**：全仓 HTTP 客户端必须显式设置 `.connect_timeout(...)` 与 `.timeout(...)`（由 `tests/no_silent_client_fallback.rs` 强制扫描），异步上下文严禁 `reqwest::blocking`。

### 9. [2026-11-15] 测试端口裸 `bind(":0")` 竞态与监听注释漂移陷阱（#75 / #78 / PR #333）
- **现象与根因**：硬编码端口或绕过 `port_alloc` 记账直接 `bind(":0")` 在 Windows Hyper-V/WSL 动态保留段会撞 `WSAEACCES (10013)` 或并发端口复用；旧注释/文档写默认 `0.0.0.0:3000` 而 `resolve_bind_ip` 实数默认回环 `127.0.0.1`。
- **防再犯铁律**：测试服务统一走 `tests/common::spawn_test_server_on_free_port` / `bind_stub_on_free_port`；监听地址说明一律以 `resolve_bind_ip` 源码为准。

### 10. [2026-11-15] 宿主机全局环境变量与 `.env` 污染测试隔离陷阱（#79）
- **现象与根因**：宿主机 `AI_API_KEY` / `AI_BASE_URL` 或根目录 `.env` 泄漏进测试进程，把未配置环境伪装成已配置。
- **防再犯铁律**：测试子进程必须 `env_clear` + 独立临时 `INNOFORGE_HOME` / `INNOFORGE_ENV_PATH`；进程内读写环境变量的测试必须加全局 `Mutex` 串行。

### 11. [2026-07-13] 图片代理 SSRF 与外部 API Key 报错泄漏陷阱
- **现象与根因**：图片代理仅用前缀判断域名存在 SSRF 风险；上游报错时 `reqwest::Error` 默认携带完整 URL（含 `?api_key=...`）导致密钥明文回显。
- **防再犯铁律**：外部图片代理必须经 `validate_patent_image_url` + `redirect::Policy::none()`；含 Key 的上游错误入日志或返回前端前必须 `.replace(&api_key, "***")` 脱敏。

### 12. [2026-12-19] FTS 回填窗口期“新索引空表 = 全站零命中”与逐条 autocommit 陷阱（[#324](../issues/324)）
- **现象与根因**：中文双字索引迁移后后台回填未追平前若直接切换查询，会把存量大库误判为无结果；逐行提交放大 fsync 与 `SQLITE_BUSY`，普通 FTS 内容表存 claims 会使大库膨胀。
- **防再犯铁律**：新 FTS 索引必须提供回填完成度判定，未追平时回退旧 FTS/LIKE；单批 DELETE/INSERT/进度更新合入同一事务，大文本派生索引优先用 contentless 表。

### 13. [2026-12-19] SSRF 校验与建连分离导致 DNS rebinding 与私网开关一刀切（[#325](../issues/325)）
- **现象与根因**：只在校验阶段解析 DNS，建连时再次解析可被重绑定；若为局域网 NAS 关闭全部私网防护，会放行云元数据端点。
- **防再犯铁律**：校验函数返回 `SocketAddr` 集合并通过 `resolve_to_addrs` 固定连接 IP；`allow_private_lan` 仅放行回环/RFC1918/ULA，云元数据与链路本地地址永久硬禁，重定向逐跳复检并禁 HTTPS→HTTP 降级。

### 14. [2026-12-19] 导入器“截断即 EOF/吞解码错误/非法列号回退游标”假成功陷阱（[#325](../issues/325)）
- **现象与根因**：`Read::take()` 达上限会被当成正常 EOF 误写 manifest；`let _ = read_to_string` 吞掉 XML 解码错误；XLSX 越界列号回退顺序游标导致错列。
- **防再犯铁律**：解压/读取上限必须以显式 `io::Error` 中止且仅在完整处理后写 manifest；XML 先读有界字节再做 UTF-8 解码；区分“无 `r` 顺序补位”与“有 `r` 非法/越界跳过且不推进游标”。

### 15. [2026-12-20] 新增测试文件未 `git add` 逃过 `no_case_data_in_repo` 与 20 字标题前缀误杀（[#327](../issues/327) / [#329](../issues/329)）
- **现象与根因**：`no_case_data_in_repo` 默认扫 `git ls-files`，本地新增未暂存文件写非白名单示例号（如 `CN118...`/`CN119...`）会漏扫直到云端红灯；流水线按 `.chars().take(20/30)` 对中文专利标题去重会把同前缀不同方案的对比专利静默丢弃。
- **防再犯铁律**：① 测试示例号一律使用 `SYNTHETIC_PUB_NUM_ALLOWLIST` 白名单号（如 `CN990001011A`/`CN990001012A`/`CN990001013B`），且新增文件 `git add` 后必须复跑 `cargo test --test no_case_data_in_repo`；② 文献/专利去重优先用规范公开号/DOI，无号时用完整规范化标题+区分字段，严禁前缀截断。
