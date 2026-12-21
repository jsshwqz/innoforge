# 更新日志 / Changelog

所有重要变更都会记录在此文件中。格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/)。
All notable changes are documented here. Format based on [Keep a Changelog](https://keepachangelog.com/).

---
## [v0.9.101] - 2026-12-21

### 检索 2.0（二）：学术文献独立规范主键、Crossref/arXiv/PubMed 摘要与 OA 全文入库闭环 / Retrieval 2.0 Part 2: Academic Canonical Keys, Crossref/arXiv/PubMed Abstracts & OA Chunking

- **多体裁规范主键与跨格式去重**：`src/types/patent.rs`（并经 `src/patent.rs` 导出）新增 `is_academic_identifier` 与 `canonical_sql_lookup_keys`，`canonical_patent_key` 优先识别 `DOI:`、`PMID:`、`ARXIV:`（剥离 `.pdf` 与版本号 `vN`）、`S2:`、`OPENALEX:`、`LOCAL-PAPER-`；`src/db/patent.rs`（`insert_patent`、`find_patent_by_number`）与 `src/db/rag.rs`（`batch_import_patents_chunked`）复用表达式索引 `idx_patents_norm_pn` 兼容裸 DOI/前缀/URL 变体，连续入库同一 DOI 恒为 `COUNT(*) == 1`。
- **补齐学术源、真实摘要与原生翻页**：
  - `src/search/providers/pubmed.rs` 增补 `efetch.fcgi` XML 真实分段摘要解析（含实体解码与失败优雅降级保留 `esummary` 元数据）；
  - 新增免费无 Key `CrossrefProvider`（`src/search/providers/crossref.rs`，JATS 摘要剥离、卷期页码/出版商/DOI/PDF 直链）与 `ArxivProvider`（`src/search/providers/arxiv.rs`，Atom XML 解析、规范 `ARXIV:` 主键、直链 PDF），同步接入 `SourceKind`、冷却熔断表、`online_chain_providers`、`/api/search/omni`（双轨及 `scope=academic`）、`/api/search/source`、`/idea` Step 2 及 `templates/search.html`；
  - 为 `OpenAlex`、`SemanticScholar`、`PubMed`、`Crossref`、`arXiv` 全部解锁 `page > 1` 原生分页，并在 `OpenAlex` 与 `SemanticScholar` 提取 OA PDF 链接填入 `pdf_url`。
- **学术 OA 全文分流与双栖论文分块入库**：
  - `src/search/enrichment.rs` 新增 `is_academic_record` 与 `academic_enrichment_candidates`——学术文献在 `enrich_patent_free` 中优先分流至 Europe PMC（含 `fullTextXML`）/ OpenAlex / Semantic Scholar / arXiv，严禁请求 Google Patents，同时补全 Google Patents 客户端 `connect_timeout(5s)`；
  - `src/rag/chunker.rs` 新增纯字符流 `chunk_academic_paper`（识别中英文 `Abstract / Introduction / RelatedWork / Methods / Experiments / Discussion / Conclusion / References` 打 `Paper:*` 标签），`src/rag/mod.rs` 新增 `build_chunks_for_record` 统一双栖切片入口；
  - `src/routes/upload.rs` `POST /api/upload/ingest-local` 提取作者与年份，并在 `spawn_blocking` 中立即写入 `patent_chunks` + `chunks_fts`（返回 `chunk_count`/`author`/`year`），上传论文立即可检索。

---
## [v0.9.100] - 2026-12-21

### 检索 2.0（一）+ 诚实可信与真实交付闭环（自 `v0.9.98` 以来首个正式功能大包） / Retrieval 2.0 Part 1 + Trustworthy Delivery & Native Track Changes

- **实测实验数据 CSV/TSV 回填与真实曲线（Schema `v29`）**：新增 `experiment_records` 表、`src/db/experiments.rs` 与 `src/routes/experiments.rs`（`POST/GET /api/ideas/:id/experiments`、`DELETE /api/ideas/:id/experiments/:exp_id`、`GET /api/ideas/:id/experiments/:exp_id/svg`），严格校验有限实数、生成确定性统计与 `[Exp:<id>]` 真实出处锚点；曲线同步嵌入项目归档包、LaTeX 论文包与期刊 Word 稿，并在项目页提供粘贴/文件上传、预览与删除闭环。
- **彻底清零假数据、假交互与无门禁子进程**：
  - 移除 `deliverables.rs` 与 `idea_reports.rs` 无条件塞入 `default_calibration_table()` 假 PID 阶跃曲线的行为，非控制类项目无实测数据时诚实输出 `【待实测 / 未执行仿真】` 占位图与说明；
  - 移除 `control_proto.rs` 中绕过 `sandbox.rs` 且忽略标定表的同步 `Command::new("python3")`；
  - 修复 `api_idea_kernel_report` 与 `resolve_pipeline_context_for_deliverables` 在流程完成清理运行期快照后返回 `no_snapshot` 的断链问题，回退读取 `idea_versions` 最新 `main` 检查点并在项目页实时展示核验摘要；
  - 修复 `fto_scanner.rs` 对化学/软件专利硬编码机械“凸轮-连杆”模板及假 BOM 百分比，移除 FTO 零命中兜底抓取无关最近 20 件专利；新增 `POST /api/ideas/:id/fto/adopt-design-around` 真实写入 `research_states.excluded_paths` 并在前端回显持久化状态；
  - 移除 `adversarial.rs` 引导编造复审案号的提示词并补齐 `<user_input>` 隔离与专利法第 33 条红线；
  - 修复 `oa_assist.rs` `api_ai_oa_fetch_refs` 漏拼 `claims`/`description` 且在异步循环内同步查库的问题。
- **真实 `ChunkIndex` 锚点核验与原生 Word 修订模式 OA 三件套**：
  - 在 `src/ai/anchor_verify.rs` 新增 `build_chunk_index_from_documents` 并实接入 `oa_core.rs`，不再传入空 `ChunkIndex::new()`；索引非空出现虚构段号/权项时精确列出幻觉锚点并将 `submission_ready` 置为 `false`；
  - 升级 `src/routes/oa_export.rs` 复用 Hirschberg `O(n)` LCS 与 `docx_export::render_rich_markdown_xml`，输出含 `<w:trackRevisions/>`、`<w:del>/<w:delText>`、`<w:ins>`、逐条权要段落、替换页（干净稿）及富文本意见陈述书的原生修订模式 `.docx`；新增 `POST /api/oa/:case_id/export/docx`，`/oa-response` 改用 POST JSON 提交完整旧/新权要与正文（不再将敏感权要拼进 URL）。
- **检索 2.0（一）双语技术词典与双轨并发（合自前一 PR）**：412 对双向 CN↔EN 专业词典（不短路未覆盖词）、专利/学术 `run_dual_track` 并发不饿死、跨语种相关性门禁以及全域检索 `PubMed`/`EPO OPS`/熔断冷却与筛选参数。
- **永久反假闭环机器守卫**：新增 `tests/anti_fake_wiring_guards.rs` 与 `tests/plan_a_honesty_e2e.rs`，把本次发现的 7 类假实现模式固化进 CI 扫描。

---
## [v0.9.99] - 2026-12-21

### 大库并发降级、CSV/TSV 流式导入与全仓异步/弹窗债务清零 / Bulk-Write Degradation, Streaming CSV Import & Async/Toast Cleanup

- **大库并发读写降级**：`api_search_vector`、`api_patents_backfill_status` 与 `api_patents_backfill_index` 全部接入 `is_bulk_write_active()`；批量导库期间向量检索即时返回 `status: "degraded"` / `bulk_write_active: true`，回填状态接口返回按数据库指针隔离的轻量缓存快照，回填触发接口即时返回 `status: "busy"`，消除 10s/60s 超时（附 `<200ms` 降级单测）。
- **CSV/TSV 流式分批导入**：在 `src/routes/patent_import.rs` 新增 `sync_stream_csv_reader` / `sync_stream_csv_file`（支持 RFC-4180 跨块引号字段、双引号转义、UTF-8 BOM 与 `GB18030` 自动解码、`.csv.gz`/`.tsv.gz` 流式解压、表头自动探测、取消标记与磁盘余量守卫），并在本地目录同步与远端同步（`patent_remote_sync.rs`）全面接入，彻底替换大体积 CSV/TSV 的整文件 `std::fs::read`（附多批次流式导入单测）。
- **全仓异步路由与批量设置收口**：将 `src/routes/{patent,idea,search}.rs` 异步处理器内残留的同步 `s.db.*` 调用全面迁入 `tokio::task::spawn_blocking`（扫描结果清零），并将 `ipc.rs`、`search.rs`、`patent_remote_sync.rs` 的多键顺序 `get_setting` 合并为 `get_settings_subset`。
- **MCP 服务升级与核心页非阻塞 Toast**：`src/bin/mcp-server.rs` 初始化输出至 `stderr` 的 `tracing_subscriber`（不污染 stdio JSON-RPC），复用共享 `McpClient` 连接，并为 `patent_search` 接入 `mode: "omni" | "vector"`（兼容原 `online: true` 参数）；保留 `src/ai/client.rs` 受 `tests/no_silent_client_fallback.rs` 约束的显式失败守卫（防静默退回无超时客户端）；在 `static/i18n.js` 与 `static/style.css` 新增仅使用 `textContent` 的 XSS 安全 `window.showToast`，清零 `templates/{index,patent_detail,search,ai,compare}.html` 全部 44 处原生 `alert(` 阻塞弹窗。

---
## [v0.9.98] - 2026-12-20

### P1 开放调研意图纠偏、CI/评测反假绿与发版链路解冻 / Survey Intent, Dedup, Anti-Fake-Green CI & Release Fix

- **开放式调研意图贯穿与去重修复（[#329](../issues/329)）**：
  - `src/pipeline/steps/{scoring,analysis,provenance}.rs` 全面贯穿 `QueryIntent::MarketLandscapeSurvey` 与 `NoveltyStatus::InsufficientEvidence`：开放式行业调研模式跳过单一专利数值评分，不在 `evidence_chain`、`research_state`、`action_plan` 或 `decision` 中写入 `"高新颖性"` 或 `"建议：申请"`；
  - `src/pipeline/steps/{search,rank}.rs` 废除 20/30 字标题前缀截断去重，改为优先按规范公开号/DOI/PMID、无号记录按完整规范化标题+区分字段去重，避免同前缀不同对比文件被误杀；`summary_to_hit` 复用 `patent_google_link` 防空号坏链；`search_web` 补齐 `.connect_timeout(10s)` 并移除 `.expect()`。
- **发版、CI 守卫、评测脚手架与隐私扫描闭环（[#330](../issues/330)）**：
  - `.github/workflows/ci.yml` 将 `release-metadata-guard` 扩展到 `push` + `pull_request` 并使用与 `release.yml` 一致的 `awk` 校验非空 Release Notes 正文；`template-guards` 纳入 `xss_hardening_guards` 与 `python3 tools/eval_suite.py --self-test`；
  - `.github/workflows/release.yml` 清理永远不触发的分支推导死代码，在构建前前置非空 Release Notes 校验，并在各平台安装包中同步附带 `innoforge-mcp`；
  - `.github/workflows/ai-review.yml` 改走带鉴权 GitHub REST API 拉取 diff 并加退避重试，解析 Gemini 响应增加空候选/`finishReason` 异常优雅降级 `exit 0`；
  - `tools/eval_cases.json` 与 `tools/eval_suite.py` 严禁 `0 hits` 得满分或 `PASS`（默认端口修正为 `3000`，示例号替换为白名单 `CN990001011A`，补 0 命中负控自测）；
  - `tests/no_case_data_in_repo.rs` 用 `OnceLock` 缓存形状正则并扩展覆盖 `tools/`、`scripts/`、`static/`；
  - `src/bin/mcp-server.rs` 对 `/api/patent/enrich/:id` 路径参数做 `urlencoding::encode`；`tools/build_patent_feed.py` 支持 POSIX/WSL 下盘符路径转换并以 `src_size + src_mtime_ns` 判定增量重压。
- **防再犯索引瘦身**：将 `docs/errors.md` 归档瘦身至 Top-15 高频跨模块避坑条目。

---
## [v0.9.97] - 2026-12-20

### P1 XSS 纵深收口、国知局插件修复与检索/工作台实盘缺陷闭环 / XSS Hardening, CNIPA Clipper & Workbench Fixes

- **XSS 纵深防御清零（[#326](../issues/326)）**：移除全部 7 个核心模板的 `DOMPurify.setConfig({ADD_ATTR: [...]})` 与局部内联事件放行（`onclick`/`onchange`/`onkeydown`/`oninput` 等），`i18n.js` 切换器、`ai.html` 重试、`search.html` 向量回填、`patent_detail.html` 头部操作/标签/OA 轮次/V-RAG 芯片、`compare.html` 工具栏与历史恢复、`office_action_response.html` 会诊/证据中心/辩论记录/论点看板全部改为 `data-*` 事件绑定或 DOM API；补齐 `escapeHtml`/`esc`/`escapeHtmlOa` 单引号转义并移除 `idea.html` 重复定义；`normalize_clipped_images` 与 `safe_images_json` 统一收口 `is_safe_image_url` / `sanitize_image_urls_json`，禁 `svg+xml`、单次序列化并转义 `<`/`\u2028`/`\u2029`；升级 `tests/xss_hardening_guards.rs` 覆盖全部模板与 `static/i18n.js`。
- **国知局检索伴侣插件修复（[#327](../issues/327)）**：默认端口统一由 `3001` 改为 `3000`，打包 `.zip` 时按校验后的请求 `Host` 动态回填默认服务地址；`normalizeServerUrl` 严格提取纯 `origin` 并禁内嵌凭据；`extractor.js` 修复 `grant_date`（不再误写 `publication_date`）、合并多段说明书、强制冒号/独立行并防止长正文覆盖发明人/申请人/标题；`background.js` 阻断来自 `sender.tab` 网页上下文的配置读写/测连（返回 403），测试连接不再覆盖已存配置；`content.js` 轻量角标计数不再触发 Canvas 抓取；`manifest.json` 增加 `optional_host_permissions`；`src/common.rs` `parse_cors_origin` 放行合法 `chrome-extension://` 与 `moz-extension://` 来源并补单测与 Node 回归守卫 `tests/cnipa_clipper_327.mjs`。
- **检索与工作台实盘缺陷闭环（[#328](../issues/328)）**：
  - `bocha.rs` 过滤非 `http(s)` URL、在错误路径脱敏 API Key，并在在线检索回退链路记入 `AttemptReport`；`classify_literature_kind` 将 `bocha_web` 与无专利号的 `http(s)` 网页线索归类为 `"web"`，检索卡片按安全外链新标签页直开避免 `/patent/https://...` 404；
  - `api_search_vector` 支持 `page`/`country`/`date_from`/`date_to`/`sort_by` 筛选排序与分页并同步前端请求；`showStats` 覆盖 `online` 模式，`exportCsv` 为 `online`/`omni`/`academic` 前端导出防公式注入的 UTF-8 BOM CSV；`api_export_csv` 批量查库输出真实 `publication_date`；
  - `openCnipaSite` 在用户手势同步栈内开窗避免弹窗拦截（清空 `opener`），`epub_search` 优先复制 `epub_keyword`；移除上传文献送往 `/idea`、`/ai` 与附件发送时的静默 `.slice()` 截断；
  - `oa_assist.rs` 对抗推演与附图视觉核对支持公开号查库解析（走 `spawn_blocking`）；`office_action_response.html` 增加 `extractText()` 并修复论点看板筛选态索引错位；`compare.html` 历史恢复清理残留上传态并回填上下文；`settings.html` 保存 Google 凭据时保留 `gemini_cli_enabled`，`api_save_serpapi` 的 `.env` 备份移入 `spawn_blocking`；`ai.html` 无草稿不锁专职角色、停止生成清理加载气泡并在重试时恢复停止按钮；`service-worker.js` 清理 `/static/` 作用域外死分支并升至 `innoforge-v8`；`tests/i18n_runtime_56.mjs` 增加英文词典零汉字断言。

---
## [v0.9.96] - 2026-12-18

### P0 讨论上下文、中文 FTS 回填、远端同步 SSRF 与导入截断安全收口 / Discussion, CJK FTS Backfill, SSRF & Import Limits

- **AI 讨论上下文不再因缺少专利或系统提示而丢失（[#323](../issues/323)）**：修复流式对话在 `patent_id` 与 `system_prompt` 同时为空时丢弃 `discussion_context` 的分支，`/compare`、OA 答复等页面上下文统一经 `<user_input>` 隔离块注入；补齐普通对话与 SSE 流式运行时 mock 测试。
- **大库中文检索回填期零命中与膨胀风险修复（[#324](../issues/324)）**：新增 SQLite v28 `patents_fts_bi` 中文单双字索引与进度表；单批回填使用单个 `BEGIN IMMEDIATE` 事务，后台任务遇到 `SQLITE_BUSY/LOCKED` 指数退避并在批量写入期间主动让路；回填未追平 `MAX(rowid)` 前自动回退旧 `patents_fts`/`LIKE` 路径；新 FTS 使用 contentless 表，避免再存一份约 5 倍体积的切分 claims；BM25 权重恢复为 7 列正确顺序。
- **向量回填空来源崩溃修复**：当专利全部为 `source IS NULL` 且没有非空来源时，来源过滤仍保留单个 JSON 参数占位符，修复 `InvalidParameterCount(1, 0)`，并补充状态查询与批处理负控测试。
- **远端同步私网可用性与云元数据硬禁（[#325](../issues/325)）**：新增显式 `allow_private_lan` 配置并贯通设置持久化、连接测试与自动同步；即使允许局域网，`169.254.0.0/16`、`fe80::/10`、`fd00:ec2::254` 与 `metadata.google.internal` 仍永久禁止；主机名校验统一去除末尾根点。
- **DNS rebinding 与重定向安全收口**：DNS 校验返回解析地址并通过 `resolve_to_addrs` 固定本次连接 IP；重定向逐跳重新校验，拒绝 URL 内嵌凭据、反斜杠路径逃逸、WebDAV `../` 越界以及 HTTPS 到 HTTP 降级；manifest 错误信息移除 query/签名参数。
- **导入压缩包与表格解析防截断、防 OOM**：`.jsonl.gz` 解压流设置总字节上限，超限返回错误且不写成功 manifest；XLSX XML 先读字节再做 UTF-8 解码，区分缺失 `r` 属性与非法/越界列引用；ZIP 实际解压字节先计入总量；manifest key 使用 canonical 同步目录，同步根校验覆盖真实数据库目录并接入 GET 状态检查与自动同步。
- **前端与版本一致性修复**：OA 答复模板恢复 `[role, content]` 二元组消息格式，完整讨论转录在独立上下文中保留 system 角色标题与消息时间戳；对比页清空工作区时同步清理讨论上下文；残留 `char-tfidf-v1` 标识统一为 `char-tfidf-v2`。
- **回归测试与契约文档**：补齐 AI 流式上下文、FTS 回填/回退、NULL source、WebDAV 路径穿越、截断 gzip、XLSX 越界列、重定向降级、sha256 失败等负控测试；重新生成 API 契约与路由清单。

---
## [v0.9.95] - 2026-12-06

### 低内存 `Vmmem` 与 SQLite 并发优化、异步卸载收口与前端 DOM/XSS 加固 / Low-Vmmem & SQLite Concurrency, Async Offloading & Frontend XSS Hardening

- **WSL2 `Vmmem` 内存降载与 4.2GB SQLite 并发优化**：`top_k_vector_matches` 有界堆 + 零逐行堆分配 BLOB 解码、`get_settings_subset` 精准子集读取、`temp_store=FILE` + `mmap_size=0`、`BulkPatentWriter` 缓存上限收敛至 `64 MB`；
- **高并发异步卸载、超时防护与零 panic 收口**：`api_search_vector` / `api_recommend_similar` / `api_patent_pdf` / `collections` 全量下沉 `spawn_blocking`、远端同步异步写盘 `tokio::fs`、补齐 `.connect_timeout(5s)` 并移除 `.unwrap()`/`.unwrap_or_default()` 隐患；
- **前端 DOM/XSS 安全加固**：`ai.html`、`idea.html`、`office_action_response.html`、`search.html` 改用 `DOMPurify.sanitize` 与安全 DOM 节点构造；
- **补齐近期合入累计记录（[PR 310](../pull/310)–[PR 321](../pull/321)）**：国知局检索伴侣插件、流式万能上传（OFD/DOCX/XLSX）、三栖抗辩模板隔离、沙箱密钥隔离与发版元数据守卫。

---
## [v0.9.94] - 2026-11-26

### 开放式行业调研模式、全域检索提速、SQLite v26、一键登录与全站实盘 QA 集中修复 / Landscape Survey Mode, Omni Speedup, SQLite v26 & Full-App QA Batch

- **开放式行业/产品谱系调研意图模式与快速模式修复（`src/pipeline/context.rs`、`src/pipeline/steps/{parse,analysis,deep_reasoning,oa_response}.rs`、`src/pipeline/state.rs`）**：
  - 零 LLM 自动识别「开放式行业与产品谱系调研（`MarketLandscapeSurvey`）」与「具体方案查新（`InventionValidation`）」，开放式调研自动切换行业全景对照表、合规/安全红线与差异化切入提示词，避免生硬套用单一专利驳回打分口吻；
  - 修复 `quick_mode` 遗漏跳过 Step 16 `GenerateOaResponse` 导致快速分析撞 60s 超时的根因（快速调研由 60,003ms 降至 681ms）；加固 `api_ai_oa_examiner_preview` 的 `<user_input>` 隔离与反编造门禁；扩展 8 题全量 Eval 套件（`tools/eval_suite.py`、`tools/eval_cases.json`，8/8 满分 100.0/100）。
- **实盘深水缺陷打包根治（`src/pipeline/steps/{search,analysis,contradiction,rank,scoring}.rs`、`src/orchestrator/engine.rs`、`src/search/enrichment.rs`、`src/ai/{client,part_topology}.rs`）**：
  - 修复自动补搜 `SearchPatents` 仅取前 3 条命中旧缓存原地空转 3 轮（多耗 3 分钟 + 14 次 AI 调用且重复写入 3 份评分/证据链）的缺陷；补搜改为检索尾部新增子查询并增量去重合并，仅在真实证据缺口（Top 匹配 < 5 或无全文切片）时触发；
  - 修复 `retrieve_rag_chunks` 传专利公开号查 `patent_chunks.patent_id`（UUID）恒返 0 切片及已富化专利未懒建切片的断链，打通 Evidence Kernel v2 真实语料与 `RankAndFilter` 专利号证据链回查；
  - 新增 AI 429 配额耗尽 180 秒短时熔断冷却（直切健康备用通道、全挂仍兜底回试主通道），清理矛盾关键词/特征卡噪声碎片、Google Patents `Claims (` 残留头与 V-RAG 附图标号公式数值误判。
- **前端路由与可视化实测缺陷集中修复（`templates/{idea,index,ai,search,patent_detail}.html`、`static/{i18n.js,style.css}`）**：
  - 修复 `/idea?id=<uuid>`（含 `&mode=chat` / `&autostart=quick|deep`）直达与首页最近项目跳转落入空白表单的 P0 缺陷，并在切换历史创意时同步浏览器地址栏与首页完成态绿点；
  - 修复 `/idea` 概览页新颖性大数字因 `background:transparent` 叠加 `-webkit-text-fill-color:transparent` 隐身白板的问题、历史抽屉 `✕` 与 `✓ 完成` 徽章重叠、宽 Markdown 表格裁切与原始 LaTeX 公式直出（共享零依赖 `formatReadableLatex`），以及英文/移动端（`390×844`）顶栏与搜索卡片评分徽章裁切。
- **（含 `v0.9.90`–`v0.9.93` 累计）**：全域混搜 0ms 词典英扩与 IPC 锚点、SQLite Schema v26 覆盖索引与规范号范围查找（624× 提速）、`scoring.rs` 溢出防护与后台 `catch_unwind`、非回环/WSL2 一键 `?token=` 自动换取 `HttpOnly` Cookie 免 F12 登录。

---
## [v0.9.93] - 2026-11-26
- 非回环 / WSL2 一键 `?token=` 自动换取 `HttpOnly` Cookie 免 F12 登录（[PR 285](../pull/285)）。

## [v0.9.92] - 2026-11-26
- 修复实案评分越界 panic、后台流水线异常兜底与中文分词单字噪声（[PR 284](../pull/284)）。

## [v0.9.91] - 2026-11-26
- SQLite 覆盖索引/规范号索引、跨境连接超时与 AI 配额熔断提速（[PR 283](../pull/283)）。

## [v0.9.90] - 2026-11-26
- 全域混搜术语表零毫秒扩写提速与 IPC 锚点补齐（[PR 282](../pull/282)）。

## [v0.9.89] - 2026-11-26
- 新增轻量脱敏质量回归 Eval 评测脚手架与基线对比门禁（[PR 281](../pull/281)）。

## [v0.9.88] - 2026-11-26
- 多源检索严格优先级早停提速、重排快速预算与分数下标对齐修复（[PR 280](../pull/280)）。

## [v0.9.87] - 2026-11-26
- 新增 EPO OPS 一键连通性测试、博查国内直连 BYOK、CLI XLSX 支持与英文词库零汉字清零（[PR 279](../pull/279)）。

## [v0.9.86] - 2026-11-26
- 支持专利表（`.xlsx`/`.csv`）一键批量导入与本地/网盘目录增量同步（[PR 278](../pull/278)）。

## [v0.9.85] - 2026-11-25
- 统一全站侧边栏切页与底部本页历史/附件区布局（[PR 277](../pull/277)）。

## [v0.9.84] - 2026-11-25
- 全站入口收口至右侧边栏（含专家角色直达），首页底部专注最近项目与快捷导入（[PR 264](../pull/264)）。

## [v0.9.83] - 2026-11-25
- 首页像素级对齐与去重美化（`960px` 统一骨架 / `3x2` 工作台矩阵）、BOM 量纲去噪、全站双语齐平与勾选导出 CSV（[PR 263](../pull/263)）。

## [v0.9.82] - 2026-11-25
- 深水区实测 P1 全清（全域中文扩写与 CRAAP、附图代理连接池重试、专利深析导出与斜体、创意报告自动加载）（[PR 262](../pull/262)）。

## [v0.9.81] - 2026-11-25
- 全站中英双语齐平（首页状态条 / 方案对比 / OA / AI 工作台 / 设置页）与动态页面标题（[PR 261](../pull/261)）。

## [v0.9.80] - 2026-11-25
- 全站真浏览器实测 P0/P1/P2 问题清零与体验打磨（[PR 260](../pull/260)）。

## [v0.9.79] - 2026-11-25
- 方案对比多文件拖拽与 Word 结论导出、首页草稿/模式跨页恢复及论文导出公开时序守卫（[PR 259](../pull/259)）。

## [v0.9.78] - 2026-11-25
- 新增 AI 全域无感混搜（专利 + 学术论文 + 本地并行聚合）、文献体裁徽章与卡片一键加入对比（[PR 258](../pull/258)）。

## [v0.9.77] - 2026-11-25
- 审查与审稿三栖抗辩（魔鬼预审 + 学术 Rebuttal）、OA 多行跨页完整恢复/拖拽/Word 导出与创新推演状态保留（[PR 257](../pull/257)）。

## [v0.9.76] - 2026-11-25
- 修复流式 AI 通道代理与热备故障转移并新增全站通用 Word（`.docx`）专业报告导出（[PR 256](../pull/256)）。

## [v0.9.75] - 2026-11-24
- 拉齐全站剩余 4 处通用格式上传与 OA 讨论全格式/视觉解析（[PR 255](../pull/255)）。

---
## [v0.9.74] - 2026-11-24

### 深度分析引擎统一与全站 Markdown 渲染收口 / Deep Engine Unification & Markdown Rendering Polish

- **专利详情页「上传对比文献」升级支持自定义 1–5 份多体裁文献混合对比（`src/routes/upload.rs`、`templates/patent_detail.html`、`static/i18n.js`）**：
  - 突破原单文件上传限制，支持同时或分批添加最多 5 份自定义对比文件（不限于专利：支持期刊学术论文 PDF、Word 交底书、TXT/Markdown、图片图纸混合上传，每份可单独移除），并新增「自定义对比重点」输入框；
  - 后端 `api_upload_compare` 自动识别文献体裁（期刊/学术论文、对比专利、图纸、交底书），按篇均分结构化文本预算并注入 `extract_whole_document_signals` 定量预挖、失效法律状态预检、预算熔断与 `<user_input>` 隔离，针对期刊论文自动开启「论文理论/实验数据/DOI × 专利新颖性/创造性」专项交叉分析（附单元测试）；
  - 前端 `uploadCompare()` 由原始 `textContent` 升级为 `renderDeepAnalysisMarkdown` + 可滚动暗色卡片，未选文件改为非阻塞内联提示。
- **全站多格式统一文件解析引擎（`src/routes/upload.rs`、`templates/search.html`、`templates/compare.html`、`templates/patent_detail.html`、`templates/index.html`、`templates/ai.html`）**：
  - 升级 `detect_type_by_magic`（细查 ZIP 清单精确区分 `docx`/`pptx`/`xlsx`/`ofd`，并识别 `ISO-10303-21` STEP、图片/RTF/CAJ 魔数）并新增零依赖原生解析器：**STEP 三维 CAD（`.step`/`.stp`，解码 `\X2\...\X0\` 中文部件名、装配树、精确三维外廓包络尺寸与圆孔/圆柱直径规格）**、**STL（Binary/ASCII 三维网格包络与面片数）**、**IGES（`.iges`/`.igs`）**、**PPTX 幻灯片**、**XLSX 表格（含共享字符串表）**、**国产版式文档 OFD（国知局电子通知书 `<ofd:TextCode>`）**、**HTML/XML 去脚本标签**与 **RTF 富文本**，同步兼容 LaTeX (`.tex`/`.bib`) / CSV / JSON / YAML / DXF；
  - 对知网 `.caj`/`.nh`/`.kdh`、旧版 Office `.doc`/`.ppt`/`.xls`、WPS `.wps` 与 AutoCAD `.dwg` 提供清晰中文转换引导提示；全站上传入口 `<input accept>` 统一口径（附单元测试）。
- **工作页跨页跳转返回自动保留状态（含 `/compare` 上传/粘贴对比文件）与 `/search` 本地文献入库衔接闭环（`src/routes/upload.rs`、`src/common.rs`、`static/i18n.js`、`templates/settings.html`、`templates/search.html`、`templates/patent_detail.html`、`templates/compare.html`、`templates/ai.html`）**：
  - 修复侧边栏进入 `/settings` 时丢弃 URL 查询参数（`location.pathname` → `location.pathname + location.search`）并在设置页顶栏增加醒目「← 返回原工作页」按钮；
  - 为 `/search`、`/patent/:id`、`/compare`（完整持久化 `uploadedData` 中所有上传/粘贴的本方案、全部对比文件与 OA 文本及其行标签、`lastAnalysisRawText` 和讨论记录，并新增「🗑️ 清空对比」按钮）、`/ai` 接入自动 `sessionStorage` 工作区快照与恢复；
  - 新增 `POST /api/upload/ingest-local` 并升级 `/search` 本地上传区（支持 PDF / DOCX / TXT / MD）：上传后自动识别体裁（专利文献 / 期刊学术论文 / 技术文档）并写入本地 SQLite + FTS5 + 语义向量库（本地搜索与向量检索立即可查），下方呈现一键下游衔接动作条（`查看入库详情` / `以此文献搜相似` / `带入方案对比（本方案或对比文件）` / `带入创新推演` / `带入 AI 助手解读`，附单元测试）。
- **修复多模态图片讨论故障转移未覆写备用模型导致连环 429 的根因 Bug（`src/ai/client.rs`、`templates/patent_detail.html`）**：
  - 根治 `send_json_body` / `try_provider_with_body` 在主模型触发 HTTP 429 切换备用通道时未将 `body["model"]` 覆写为备用通道模型名（导致所有备用模型仍请求已限额主模型并连续撞 429 达 55 秒）的缺陷，并自动跳过不支持视觉的纯文本备用模型、精准区分「HTTP 429 配额/频率超限」与「模型不支持多模态看图」（附单元测试）；
  - 修复前端把 `AI 调用失败:` 错误文本当作正常回复写入聊天记录的问题，改为展示带重试按钮的错误卡片。
- **多专利技术对比矩阵均衡上下文与全文预挖增强（`src/routes/ai.rs`）**：
  - `api_ai_compare_matrix` 为 2–5 篇专利按篇数均分结构化文本预算（避免首篇超长说明书挤占导致后几篇权要被截断），同步注入法律状态标识与 `extract_whole_document_signals` 预挖信号。
- **全站残留原始 Markdown `<br>` 直出与重复 Emoji 彻底清零（`templates/search.html`、`templates/patent_detail.html`、`templates/compare.html`）**：
  - `templates/search.html` 新增 `renderSearchMarkdown`（支持标题、暗色表格、代码块、列表与行内 LaTeX 净化），全面接管 `📊 跨文档深度对比矩阵`、`⚠️ 侵权风险评估`（同步扩宽弹窗至 `860px`）、`🤖 批量深度研发简报` 与 `🧠 AI 检索结果趋势空白点分析`；
  - `templates/patent_detail.html`（AI 问答历史/实时回复/导出结论）与 `templates/compare.html`（多轮讨论/导出结论）统一接入 Markdown 渲染与 `DOMPurify.sanitize`，并消除导出结论标题重复 `📝` 图标与奇数条聊天记录潜在越界。

---
## [v0.9.73] - 2026-11-24

### 性能、工程精度与双语体验提升 / Performance, Precision & Bilingual Polish

- **专利详情页相似专利推荐提速 3000×（`41–60s → <15ms`）与去重自排除修复（`src/routes/patent.rs`）**：
  - 将 `GET /api/patent/similar/:id` 从「每次打开详情页无条件触发全源在线搜索 + LLM 编排（耗时 41–60s 且消耗外部配额）」重构为**本地库优先（Local-First）**：基于 `extract_query_words` 中文关键词分词 + IPC 四位小类命中双通道毫秒级召回并按相关度排序，本地命中 ≥ 3 件时即时返回（零外网耗时、离线可用）；仅本地稀疏时以 `10s` 硬超时做有限在线补全；
  - 修复仅按 `id` 排重导致同公开号不同 UUID 的当前专利自我推荐的问题，改为 `id` + 规范化 `patent_number` 双重自排除与去重（附回归单测）。
- **工程交付包 BOM 清单精准区分硬件件与物理机理/工艺流程（`src/pipeline/steps/deliverables.rs`）**：
  - 修复 `build_bom_items` 将特征卡 `key_relations` 与 `process_steps` 盲目归类为「外购标准件/执行器」与「传感与控制件」的问题，引入确定性硬件执行与传感电控特征识别：纯物理相关性规律（如 `R90 细度与燃烧效率呈负相关`）归类为「工艺/机理约束（非硬件件）」，纯工艺流转步骤（如 `原煤入磨→研磨→喷燃`）归类为「工艺流程/软件策略（非硬件件）」，且不再污染电控 IO 规格表中的硬件执行单元清单（附反作弊单测）。
- **首页 (`/`) 全量中英双语打通与跨版本静态资源防陈旧缓存根治（`src/common.rs`、`static/i18n.js`、`templates/index.html`）**：
  - 修复 `serve_static_embedded` 硬编码 `Cache-Control: public, max-age=3600` 导致用户升级版本后 1 小时内浏览器继续命中旧版 `i18n.js`/`style.css` 缓存而出现原始 i18n 键名泄漏的 P0 隐患，全面切换为 `Cache-Control: no-cache` + 编译期 SHA-256 `ETag`（支持 `304 Not Modified`）并为首页静态脚本附带 `?v={{version}}` 强制破除旧版残留缓存（附单元测试）；
  - 补齐 `home.*` 与 `sidebar.*` 完整中英字典及 `data-i18n` / `data-i18n-placeholder` 绑定，联动 `setMode()` 与 `_onI18nLangChange` 回调，切换侧边栏语言下拉框时首页主区、四位虚拟专家工作台、侧边栏标题（`创研台`/`导航`/`语言`）、推演模式与 2×2 功能卡片即时完整切换双语。

---
## [v0.9.72] - 2026-11-24

### 修复与深度打磨 / Fixed & Polished

- **专利详情页 (`/patent/:id`) 两大 P0 空白页签与深层剖析渲染修复（`templates/patent_detail.html`）**：
  - 修复 `#tab-ai-chat` 缺失闭合 `</div>` 导致 `🔗 引文与同族`（`#tab-citations`）与 `OA 答复时间线`（`#tab-oa-timeline`）被嵌套隐藏、点击完全空白的 P0 缺陷；
  - 升级 `renderDeepAnalysisMarkdown` 支持 `####` 四级标题、常见行内 LaTeX 符号/单位自动转洁净 Unicode（`$0.5\text{ mm}$` → `0.5 mm`、`$\rightarrow$` → `→`、`$\ge 120^\circ\text{C}$` → `≥ 120°C`）与表格首列最小宽度，并为 `#ai-summary` / `#claims-analysis-result` 增加 `max-height: 75vh; overflow-y: auto;` 防止 2,500–4,100px 长报告撑爆页面；
  - 修复详情页元信息空态：自动同步 `#legal-status-badge`、空 IPC/CPC 芯片显示 `暂无`、隐藏无收藏夹时的孤立 `|` 分隔符、同步侧边栏 `✅ 已加载` 状态并清理相似专利列表空字段分隔符。
- **V-RAG 附图标号解析器支持 Google Patents / CNIPA 双换行多列表格（`src/ai/part_topology.rs`、`templates/patent_detail.html`）**：
  - 修复双换行多列图例表（`附图标号说明：\n\n标号\n\n名称\n\n10\n\n定子总成...`）被提前截断且行内正则 `\s*` 跨行错配产生 19 条假异名误报的根因（新增格式 D 多列图例解析 + 行内匹配限水平空白 `[ \t]*` + 回归单测）；
  - 强化 `jumpToNumeralInTab` 跳转说明书/权利要求时的醒目高亮聚焦与滚动定位。
- **设置页 (`/settings`) 热备校验显隐与模型路由归一化（`templates/settings.html`、`src/routes/mod.rs`）**：
  - 修复 `#backup-status-msg` 因 `.status-message` 默认 `display: none` 导致点击「🔍 校验热备份完整性」与导出热备后结果完全不可见的 P0 缺陷；
  - 统一 `model_routing_snapshot` 去除不一致的 `models/` 前缀，优化 Token 熔断三列底部对齐与 API Base URL 通用占位符。
- **创意报告与 OA 导出边界体验收口（`templates/idea.html`、`templates/office_action_response.html`、`src/pipeline/steps/deliverables.rs`）**：
  - 修复待推演创意点击「完整版」报告渲染空白框的问题；收紧 `#paper-latex-template` 下拉框宽度避免独占整行；过滤期刊关键词中的口语双字停用词（如 `先分`/`来聊`/`一下`）；OA 导出 Word 套件增加空表单非阻塞 Toast 防护。

---
## [v0.9.71] - 2026-11-24

### 新增与深度提质 / Added & Quality Elevation

- **AI 工作台 (`/ai`) 全面重构与两位实战专家预设上线（`src/types/chat.rs`、`templates/ai.html`）**：
  - 新增 `patent_drafting_coach`（✍️ 专利高质量撰写辅导：独立权要剥离非必要限定防写窄 + 从属权要梯度 + 面向未来 3–5 年替代实施例布局）与 `academic_paper_assistant`（🎓 学术论文与综述助手：严禁编造 DOI + 专利法第 22.2 条防破新颖性安全锁）两个官方角色预设（附 7 预设解析单测）；
  - 修复 `<textarea autofocus>` 导致 `/ai` 顶栏 `<h2>AI 助手</h2>` 在首屏被滚出视口的布局缺陷；
  - 彻底替换 `escapeHtml().replace(/\n/g, '<br>')` 纯文本直出为完整 Markdown 渲染器（支持标题、表格、代码块、引用块、列表与分隔线），修复历史消息奇数条崩溃隐患与导出结论重复 emoji，并新增 4 组一键专家起手模板、清空对话按钮、URL `?role=` 直达与发送中防重复提交。
- **FTO 侵权评估、批量摘要与检索结果分析全面升级为全文档深度引擎（`src/routes/ai.rs`、`src/ai/patent.rs`）**：
  - `api_ai_risk_assessment` + `assess_infringement` 接入预算熔断、确定性法律状态预检（`is_patent_inactive` 自动标识已失效/撤回/驳回专利不得误判为高侵权风险）及 `extract_whole_document_signals` 全文定量参数/拓扑预挖；
  - `api_ai_batch_summarize` + `batch_summarize` 升级为融合权利要求、说明书节选与预挖信号的结构化研发简报，替代原 500 字摘要 2–3 句浅层总结；
  - `api_ai_analyze_results`（`POST /api/search/analyze`）废除 100 字摘要截断，按 ID/公开号查库富化 IPC、全文摘要、权要节选与定量参数锚点，切至 `ModelRole::DeepReasoning` 输出未来 3–5 年趋势与真实空白点，并在 `templates/search.html` 补齐「🧠 AI 趋势与空白点分析」直达按钮。
- **本地检索去重分页稳定性与全局交互修复（`src/routes/search.rs`、`templates/index.html`、`static/i18n.js`、`static/style.css`）**：
  - 修复 `api_search` 仅在单页内去重并扣减总数导致的翻页总数漂移与单页条目不足缺陷，改为跨页窗口全局按富文本完整度去重后再稳定分页（附回归单测）；
  - 首页 (`/`) 新增「四位虚拟专家工作台」直达条（检索员 / 技术分析师 / 专利代理师 / 学术论文助手）、功能卡片改为 2×2 对称网格、补齐空输入即时校验提示；
  - 修复 `static/i18n.js` 中 `DOMPurify.sanitize` 剥离 `#lang-switch` `onchange` 属性导致语言切换失效的问题，新增 `<=900px` 移动端顶部导航栏回退与暗色原生复选框适配。

---
## [v0.9.70] - 2026-11-23

### 修复与深度质量提升 / Fixed & Quality Elevation

- **数据库查重优先序修复（`src/db/patent.rs`）**：
  - 修复 `Database::get_patent` 与 `Database::find_patent_by_number` 在历史库同专利号存在“旧摘要浅层行 + 新全文富化行”时无 `ORDER BY` 误返回空权要/空说明书旧行的缺陷，优先精确匹配 `id` 并按 `(LENGTH(claims)+LENGTH(description)+LENGTH(images)) DESC` 命中全文最完整记录（附回归单测）。
- **两篇专利深度对比全面升级（`src/routes/ai.rs`、`templates/compare.html`）**：
  - 将 `POST /api/ai/compare` 从浅层 1–9 通用提示词升级为「首席总工 × 资深专利代理师」全文档深度对比，接入预算熔断器、`ModelRole::DeepReasoning` 路由及 `extract_whole_document_signals` 全文定量参数/部件拓扑/隐藏实施例预挖，并保留 `依据N：`/`建议N：`/`结论：` 可核验锚点；
  - 修复 `compare.html` 中 `autoFetchRefs()` 异步竞态覆盖手输专利号与推荐标题张冠李戴缺陷，将来源标签改至独立子行对齐输入框右边缘；补全 Markdown 渲染器的 `# `、`> `、`---`、`code` 单元格及表格首列最小宽度。
- **OA 答复页三大核心工具真实接线与防误绿修复（`templates/office_action_response.html`、`src/routes/patent.rs`、`src/routes/oa_assist.rs`、`src/ai/oa_matrix.rs`）**：
  - 修复 `runNumeralConsistencyCheck`、`buildOaFeatureMatrix`、`exportOaWordKit` 均错误读取不存在的 `current-claims-input`（正确 ID 为 `current-claims`）导致现行权利要求完全被忽略的 P0 断链；
  - `api_ai_numeral_consistency_check` 与 `api_ai_oa_feature_matrix` 升级为支持直接输入本地专利号/ID 自动加载全文与说明书锚点；0 标号场景严禁返回 `passed: true` 绿标，改为 `insufficient_input: true` 琥珀色提示（附负面反作弊单测）；
  - `split_atomic_features` 过滤“附图标记说明”与纯标号图例行，避免误列为原子特征 `F1`；三维矩阵表头加 `white-space: nowrap` 与横向滚动容器防竖排折行，结果区渲染后自动平滑滚动至视口；`restoreOaUi` 清理 0 字符失效草稿防误锁输入框。
- **创意推演页闭环补齐（`templates/idea.html`、`src/routes/feature_cards.rs`、`src/pipeline/steps/deliverables.rs`、`src/routes/idea_reports.rs`）**：
  - 接通 `Minimal Diff 2.0` 前端可视化卡片（创造性贡献 4 级徽标 + 专利法审查基准 + 三步法逐条映射）；
  - 为特征卡提取（`feature-cards-generate`）与语义差异对比（`feature-cards-diff-semantic`）补齐 `log_ai_call` Token 记账并实时刷新页面消耗统计；
  - 过滤 `build_bom_items` / 期刊手稿中的单字与口语碎片关键词噪声；修复技术版报告泄漏内部字段名 `web_results 和 patent_results`；升级 `idea.html` Markdown 渲染（表格单元格转义/加粗/代码、引用块、分隔线）；为「待推演」历史创意展示原始描述与「🚀 立即启动深度推演」按钮，窄屏选创意自动收起抽屉并汉化记忆页空态提示。

---
## [v0.9.69] - 2026-11-23

### 新增与增强 / Added & Enhanced

- **`v0.7.0` 研发问题结构化四元组拆解器（`src/pipeline/steps/decompose.rs`、`POST /api/idea/decompose`）**：
  - 在查新与推演启动前将模糊创意拆解为可交互微调的「核心技术对象 + 量化目标效果 + 工程边界约束 + 核心物理矛盾对 + 推荐检索词」（支持快模型通道与零联网确定性基线兜底）；
  - `templates/idea.html` 新增「🧩 四元组结构化拆解」按钮、四元组微调面板与「✅ 回填为结构化描述」闭环。
- **`Minimal Diff 2.0` 创造性实质贡献分级（`src/routes/feature_cards.rs`）**：
  - 为特征卡片最小差异对比新增 `minimal_diff_v2` 创造性贡献 4 级判定（`unexpected_effect` 预料不到的技术效果 / `synergistic_effect` 协同增效 / `cross_domain_transfer` 跨领域转用 / `routine_substitution` 常规公知置换 / `no_substantive_diff` 无实质区别）及专利审查指南三步法映射表（附负面反作弊测试拦截虚高评级）。
- **补齐第三类核心报告 `GET /api/idea/:id/report?type=patent`（专利代理师实战版）**：
  - `src/routes/idea_reports.rs` 新增 `type=patent` 专业报告，涵盖 D1/D2 Claim Chart、三步法三元映射表、独立/从属权利要求攻防梯度布局树、防自我窄化与面向未来 3~5 年演进的替代实施例布局建议及专利法第 26.4/22.3 条静态合规自检表；
  - `templates/idea.html` 报告页签新增「⚖️ 专利代理师版」一键切换入口。
- **表驱动四角色 AI 模型路由收口（`src/ai/router.rs`、`GET /api/settings/model-router`）**：
  - 新增 `ModelRole::{FastRewrite, DeepReasoning, VisionMultimodal, StrictJsonVerifier}` 唯一权威常量路由表、`AppConfig::ai_client_for_role` 与 `model_routing_snapshot`，并在 `templates/settings.html` 新增「🧭 四角色 AI 模型路由表」透明化状态面板，完成 `0.9.x` 主线 6 版规划全面闭环。

---
## [v0.9.68] - 2026-11-23

### 新增与增强 / Added & Enhanced

- **`ResearchState` 跨轮次读取 `excluded_paths` 负向约束闭环（`src/orchestrator/constraints.rs`、`engine.rs`）**：
  - 彻底打通 `src/db/research_state.rs` “只写不读”断链：`Orchestrator::run` 启动时自动加载持久化 `ResearchState` 合并至当前上下文，并将 `excluded_paths` 作为「⛔ 跨轮次负向硬约束」注入 `expand`、`deep_reasoning`、`deep_analysis_simple` 与 `action_plan` Prompt；
  - 新增确定性后置拦截器 `enforce_excluded_path_guard`（识别正面复用已排除路径并放行明确否定语境），违规时实质置顶拦截警示横幅并登记待验证缺口（附负面反作弊测试）。
- **Pipeline 步骤级检查点快照回滚与分支重跑（`GET /api/idea/:id/checkpoints`、`POST /api/idea/:id/checkpoint/rollback`）**：
  - 新增 `Database::get_idea_version_by_id` 与 `PipelineStep::from_name`，支持在 `templates/idea.html` 的版本历史页签中查看所有步骤检查点、追加已排除路径负向约束或局部微调描述，一键创建新分支并从指定历史步骤向后重跑（原主线快照零破坏）。
- **基于 `open_questions` / 盲区的限次自动补搜闭环（严格硬控上限 2 轮）**：
  - `PipelineContext` 新增 `auto_refill_rounds` 计数与 `MAX_AUTO_REFILL_ROUNDS = 2` 硬上限，当 `AiDeepAnalysis` 完成后检测到未覆盖的新对比证据缺口且通过 `v0.9.65` 预算熔断检查时，自动派生子查询回跳 `SearchPatents` 补搜（上限 2 轮严格受反作弊单测守卫）。

---
## [v0.9.67] - 2026-11-23

### 新增与增强 / Added & Enhanced

- **IPC 子空间自动锚定与跨领域同词噪声过滤（`src/search/ipc_anchor.rs`）**：
  - 融合「候选专利真实 IPC 分布 + 确定性工程领域词典」自动推导 Top-1~3 IPC 4 位主小类子空间（如 `H02K`/`F28D`/`H01M`），接入 `/api/search/online`、`/api/search/vector` 与 `/api/search/source`；
  - 支持前端一键勾选/取消锁定 IPC 子空间过滤跨领域同词噪声（附负面反作弊测试拦截异域同词文献）。
- **新增 `Semantic Scholar` 与 `PubMed` 学术检索源（`src/search/providers/semantic_scholar.rs`、`pubmed.rs`）**：
  - 接入 Semantic Scholar Graph API（保留真实 DOI、总引用数与高影响力引用数）与 NCBI PubMed E-utilities（两段式 `esearch` + `esummary`，覆盖生物医学与医工交叉期刊），并恒登记至在线多源降级链尾（`SerpAPI → GooglePatentsXhr → EPO OPS → OpenAlex → SemanticScholar → PubMed`）；
  - 新增 `POST /api/search/source` 端点，支持检索空间透明化面板对任意失败/跳过/0 命中数据源一键「🔄 单源补搜」。
- **`CRAAP` 五维来源可信度评分、多源三角互证与检索空间透明化面板（`src/search/craap.rs`、`templates/search.html`）**：
  - 基于时效性（C）、相关性（R）、权威度（A1）、实体核验准确度（A2）与文献客观度（P）确定性计算 0~100 分与 A/B/C/D 等级，识别跨独立源交叉印证并展示 `🔺 多源互证` 徽标；
  - 升级搜索页顶部诊断面板为「🔭 检索空间透明化面板」，展示各源耗时、命中数、去重数、IPC 滤噪数与一键单源补搜。
- **Idea 流水线全文档深度研发推演重构（`src/pipeline/steps/deep_reasoning.rs`、`analysis.rs`）**：
  - 废除 6 个脱离文档的抽象哲学角色及 `120/150/500` 字裸截断，改为 6 个扎根全文档与真实物理规律的「首席总工 × 资深专利代理师 × 未来 3~5 年演进卡位」维度，充分消费 `enrich_top_n` 富化全文与 `extract_whole_document_signals` 预挖定量参数/拓扑/未权要隐藏宝藏，同时严格保留 `[引用N]` 1 基证据溯源对齐。

---
## [v0.9.66] - 2026-11-22

### 新增与增强 / Added & Enhanced

- **`T2.5` 异步 SSE OCR 进度流（优先对接 Umi-OCR）与 4 类结构化错误码**：
  - `src/routes/upload.rs` & `src/common.rs`：新增 `POST /api/upload/extract/stream` SSE 接口，大扫描件 PDF 优先调用 `Umi-OCR` 异步文档识别并逐页实时推送 `event: progress`（`page X/Y` 与百分比），杜绝单请求同步长阻塞超时；
  - 新增确定性预检函数 `inspect_pdf_integrity` 与 4 类机器可判定错误码（`ERR_PDF_ENCRYPTED` 加密 PDF、`ERR_FILE_CORRUPTED` 损坏/截断文件、`ERR_OCR_UNAVAILABLE` 无可用 OCR 引擎、`ERR_FILE_TOO_LARGE` 超体积上限）及排障 `hint`，同时清理 `upload.rs` 残留的 3 处个人 Windows Python 绝对路径硬编码；
  - `templates/search.html` 接入 `/api/upload/extract/stream` 实时进度条与结构化错误码提示。
- **V-RAG 附图标号 ↔ 正文双向高亮与交底书标号一致性静态核查**：
  - `src/ai/part_topology.rs`：扩展 `check_numeral_consistency` 静态核查器，确定性检出三类撰写低级错误——`FIGURE_OR_LEGEND_ONLY`（图中有号正文未提）、`TEXT_ONLY_MISSING_IN_FIGURE`（正文有号附图/图例缺失）、`NAME_INCONSISTENT_FOR_SAME_NUMERAL`（同一标号前后部件名称不一致），并输出带全文上下文片段的部件标号索引；
  - `src/routes/patent.rs` & `src/common.rs`：新增 `GET /api/patent/:id/numeral-check` 与 `POST /api/ai/numeral-consistency-check`；
  - `templates/patent_detail.html` 实现正文/权要标号点击联动切换并高亮附图部件卡、点击部件卡反向高亮正文引用段并支持一键跳转定位；`templates/office_action_response.html` 新增「🔢 标号一致性核查」按钮与交互结果面板。

- **全文档深度研发知识挖掘引擎升级（根治单篇/权要/对比分析浮于表面）**：
  - `src/ai/patent.rs` & `src/routes/ai.rs`：新增确定性全文档信号预挖器 `extract_whole_document_signals`（在调用专家大模型前，先从权利要求 + 说明书全文提取真实定量工程参数窗口、部件连接拓扑与“仅说明书披露未写入权利要求书的隐藏部件”）；
  - 升级 `summarize_patent_deep`（传入完整说明书 + 预挖信号，使用 `ai_client_expert` 输出因果物理链/定量参数表/失效边界/说明书隐藏宝藏/规避靶点/二次研发切入点）、`analyze_claims_deep`（权利要求 × 说明书交叉剖析多余限定、26.4 条支撑弱点与可落地规避方案）及 `compare_multiple`（跨文档共性瓶颈 + 跨专利嫁接空白点 + FTO 绕行通道）；
  - `templates/patent_detail.html` 新增 `renderDeepAnalysisMarkdown`（XSS 安全渲染标题、加粗、代码与 Markdown 表格），告别原始 `###` / `|---|` 文本堆叠。
- **真实浏览器 + 759 篇专利库实测打磨（检索去重校准、标号 92% 降误报、法律状态与入库去重合并）**：
  - `src/db/patent.rs`：修复 `insert_patent` 使用 `%CN% + LIMIT 200` 导致大库同公开号重复入库并覆盖已富化字段的缺陷，改为精确按规范专利号检索合并保留全文/附图/PDF/IPC/法律状态；
  - `src/db/vector.rs` & `src/routes/search.rs` & `templates/search.html`：修复跨空格伪 N-Gram 拼接，增加专利级聚合去重、512 维底噪门禁、诚实校准相关度与真实 `matched_snippet` 命中片段卡片展示；
  - `src/ai/part_topology.rs` & `src/pdf_drawings.rs` & `src/routes/patent.rs` & `templates/patent_detail.html`：支持全部三种 CNIPA 图例格式并过滤温度/百分比/日期/申请号伪标号（10 篇真实全文专利误报由 88 条降至 7 条，8/10 篇 0 误报）；老扫描件附图新增墨迹外接框自动去白边裁切与白底内边距防黑字贴边；修复已授权专利被历史 `Substantive examination` 事件误判为「实审中」及法律事件重复拼接的问题；修复详情页跨 Tab 跳转激活态与说明书标号高亮滚动、OA 页工具栏分组、Idea 页 9-Tab 换行与窄屏历史抽屉及 Settings 按钮样式。

## [v0.9.65] - 2026-11-21

### 新增与增强 / Added & Enhanced

- **`MB0b` 本地语义向量检索闭环与存量断点回填（`/api/search/vector` + `char-tfidf-v2`）**：
  - `src/db/vector.rs` & `src/vector/mod.rs`：将 `compute_tfidf_embedding` 升级为 512 维带符号 FNV-1a 特征哈希（`fnv1a_hash_gram`）+ 专利高频套话 IDF 降权（`patent_ngram_idf`，将“一种/包括/装置/所述”等套话权重压至 `0.08`，提升 3-gram/4-gram 专业术语区分度至 `1.25`/`1.45`）；
  - 新增 `GET /api/patents/backfill-status` 与 `POST /api/patents/backfill-index`（`backfill_embeddings_and_chunks_batch`），支持对存量专利分批幂等补齐 `char-tfidf-v2` 向量与 `patent_chunks` 段落分块索引；
  - `src/routes/search.rs`（`api_search_vector`）与 `templates/search.html`：前端检索模式新增「🧠 语义向量检索 (本地)」，融合 BM25 + 向量余弦相似度 + 段落级 RRF（`search_chunks_hybrid_rrf`），返回完整专利卡片、命中段落标签 `[Claims]`/`[Embodiment]` 及一键后台补齐存量向量索引进度条。
- **全链路 Token 记账与单日/单创意预算硬熔断**：
  - `src/db/cost.rs`：新增 `log_ai_stream_or_call`（支持流式 SSE 精确 usage 或字符级确定性估算）、`get_today_total_usage`、`get_idea_token_summary`、`get_ai_budget_status`、`save_ai_budget_settings` 与 `check_ai_budget_circuit_breaker`；
  - `src/orchestrator/engine.rs`、`src/routes/ai.rs`、`src/routes/idea.rs`：在 13 步流水线每步执行前及 `/api/ai/chat`、`/api/ai/chat/stream`、`/api/idea/chat`、`/api/idea/analyze`、`/api/idea/pipeline` 入口执行预算硬熔断校验，并在 `ai_client` 与 `ai_client_fast` 双通道完成全链路调用记账；
  - 新增 `GET /api/idea/:id/token-usage`、`GET /api/settings/ai-budget`、`POST /api/settings/ai-budget`，并在 `templates/idea.html` 顶部展示当前创意累计调用次数与 Token 消耗徽标，在 `templates/settings.html` 新增「🛡️ AI 调用次数与 Token 硬熔断设置」卡片。

## [v0.9.64] - 2026-11-21

### 修复与增强 / Fixed & Enhanced

- **专利 PDF 文档真实单张附图提取（彻底根治拿整本 PDF 套 iframe 或全页转图充数）**：
  - 新增 `src/pdf_drawings.rs` 与 `POST /api/patent/:id/extract-pdf-drawings`（并在 `enrich_patent_free` / `api_enrich_patent` 中自动触发）：优先从 PDF 页面资源字典提取真实嵌入的图像对象（`Subtype /Image`，支持 `/DCTDecode` JPEG 与 `/FlateDecode` 位图转 PNG），按尺寸、像素面积与长宽比过滤顶部条形码、二维码、印章与微小符号，并严格排除封面文字区、`权利要求书` 及纯文字 `说明书` 页；对无文本层扫描件 PDF（含 `/CCITTFaxDecode` Group 4 传真流）在纯 Rust 中解码位图并通过文字行周期密度剔除文字页，仅提取末尾 `说明书附图` 专属页附图区；
  - `templates/patent_detail.html` 移除用整本 PDF `<iframe>` 顶替图纸页签的应付逻辑，「📑 查看原版 PDF」作为标题栏独立辅助按钮存在；
  - 新增“权利要求书纯文字页 + 纯文字说明书页 + 说明书附图页 + 小尺寸印章”合成 PDF 反作弊单测（`anti_cheat_pdf_drawing_extractor_excludes_text_pages_and_stamps`）。
- **全仓 OCR 通道统一优先接入 Umi-OCR（根治 `upload.rs` 与 `extraction.rs` 两张皮）**：
  - `src/ai/extraction.rs` 的 `extract_ocr` 与 `src/routes/upload.rs` 统一优先调用已配置的 `Umi-OCR`（`UMI_OCR_BASE_URL`，默认 `http://127.0.0.1:1224`），仅在 `Umi-OCR` 不可达时回退 `pdftoppm + tesseract`。
- **`finalize.rs` 证据与事实核验门禁真阻断 + 剩余 6 处裸截断清零**：
  - `src/pipeline/steps/finalize.rs` 与 `provenance.rs`：当 `fact_check_rejected` 或 `should_suppress_decision(&kernel_report)` 命中时，不再仅打 `tracing::warn!`，而是清空 `ctx.decision`、抑制正面申请/放弃/转向结论并在报告顶部注入显式 `【证据与事实核验门禁拦截声明】`；
  - `src/ai/patent.rs`（`summarize_patent`、`analyze_claims`、`assess_infringement`）、`src/routes/ai.rs`（`resolve_compare_item`、`api_ai_compare_matrix`、`resolve_references`）与 `src/routes/upload.rs`（`api_upload_compare`）剩余裸 `truncate_for_ai` 硬截断全部升级为 `structured_patent_excerpt`（100% 保留权利要求全文 + 说明书关键实施例选段）。
- **`:3001` 实测有效修复合入与规约/复盘沉淀**：
  - `src/routes/settings.rs` & `src/search/providers/serpapi.rs`：`api_serpapi_balance` 移除 `reqwest::blocking` 改用异步客户端并对错误输出脱敏 `api_key`；
  - `src/routes/mod.rs` & `src/routes/idea_ops.rs`：跨服务商残留模型自动纠偏回退，`/api/ai/models` 过滤非对话模型；
  - `templates/ai.html`、`patent_detail.html`、`compare.html`：AI 对话支持 `📎` 附件与粘贴截图、权要分析计时与取消、多专利对比选中主专利自动带出引证/相似对比文献；
  - `AGENTS.md` 新增 `§2.8 工程真实性与熔断铁律`、`§3.2` `< v1.0` 版本红线与 `Step 7` 强制版本复盘门禁；`docs/errors.md`（Top-15 活索引第 1、2 条）与 `docs/feedback.md` 补齐复盘落盘。

## [v0.9.63] - 2026-11-19

### 修复 / Fixed

- **检索版面与每页条数对齐**：
  - 修复 `static/style.css` 中 `.search-grid` 固定 5 列导致 7~8 个筛选控件换行错位的问题，改为自适应均衡网格；
  - `templates/search.html` 为 `#page-size` 补充 `onchange` 自动重搜，并在结果汇总栏明确展示「本页实际条数 / 设定条数」及上游源单页上限提示。
- **专利详情图纸与原始 PDF 加载修复**：
  - 修复 `src/routes/patent.rs` 中 `/api/patent/image-proxy` 错误启用 `.no_proxy()` 导致代理环境下无法拉取 `patentimages.storage.googleapis.com` 附图的问题，并放行 `application/pdf` 与 `image/tiff`；
  - `src/search/enrichment.rs` 免费补全 `enrich_patent_free` 同步从 Google Patents HTML 提取高清附图 URL 与原始 PDF 链接；
  - `templates/patent_detail.html` 自动补全补充「已有正文但缺少图纸」判定，且图纸加载失败时保留错误提示与重试入口而非静默隐藏。
- **Gemini `model is not found` 与 AI 自动容灾修复**：
  - `src/ai/client.rs`、`src/routes/mod.rs`、`src/routes/idea_ops.rs` 对 Googleapis 通道自动剥离 `models/` 前缀，避免 `models/gemini-...` 触发 404；
  - 修复 `send_openai_request` 末次重试仍返回 `Ok("AI 错误：...")` 导致跳过备用模型链的缺陷，对 400/404 立即返回 `Err` 触发多模型降级，并扩充 `GEMINI_FALLBACK_CHAIN`。

## [v0.9.62] - 2026-11-19

### 补强与收官 / Verified & Closed

- **任务板遗留闭环与验证守卫补齐（[issue 78](https://github.com/jsshwqz/innoforge/issues/78) / [issue 67](https://github.com/jsshwqz/innoforge/issues/67) / [issue 90](https://github.com/jsshwqz/innoforge/issues/90)）**：
  - **RAG `chunks_fts` + RRF 验收闭环**：`src/db/tests.rs` 新增 `fresh_install_schema_matches_migrated_schema` 守卫全新库（`0 -> 25`）与升级库（`v24 -> v25` + `backfill_chunks_fts`）的 `sqlite_master` 及表列结构完全一致；`src/db/rag.rs` 新增 `hybrid_rrf_terminology_recall_benchmark_cn990001001a` 量化对比多术语召回指标。
  - **浏览器中英双语 E2E 回归**：`scripts/e2e_test.mjs` 升级至 92 项断言（`checkI18nRuntimeSwitch`），在 `/search` 与 `/settings` 页面动态切换 `setI18nLang('zh')` / `setI18nLang('en')`，验证英文模式下零中文残留、无裸键名回退，中文模式下正确渲染。
  - **Docker 与监听文档对齐及契约守卫**：新增 `tests/dockerfile_contract.rs` 静态守卫 `Dockerfile` 的嵌套目录复制（`templates/`、`static/`）与构建/监听配置；更新 `README.md` Docker 构建未进 CI 说明、`INNOFORGE_ACCESS_TOKEN` 容器示例以及桌面默认回环 `127.0.0.1:3000` 安全契约。

## [v0.9.61] - 2026-11-19

### 增强 / Enhanced

- **Batch 11 / 12 / 15 / 16 四大实审补强**：
  - **Batch 11**：`/api/patent/:id/legal-status` 补挂 `PATCH` 别名；增强 Google Patents / SerpAPI 法律事件解析回填并与 FTO 失效自动标绿联动；
  - **Batch 12**：新增 `PUT /api/ideas/:id/claims` 权利要求树事务性批量保存接口；`claim_validator` 新增「独立权利要求主题名称与发明名称一致性」(`SYNTAX_TITLE_MISMATCH`) 及「纯功能性限定无结构/算法实施例支撑」(`ART26_4_PURE_FUNCTIONAL`) 自检；
  - **Batch 15**：将 `oa_drift` 禁止反悔一致性冲突校验（`detect_estoppel_conflicts` / `check_estoppel_consistency`）接入提交前 `pre_submission_check` 硬拦截与流式答复元信息；
  - **Batch 16**：`GET /api/ideas/:id/paper/latex-bundle` 支持 `?template=ctexart|ieee|elsevier` 中文工程核心期刊/英文 IEEE 模板切换（中文内容默认 `ctexart`），并将 `main.tex`、`references.bib`、`simulation_curve.svg` 与 `paper_manuscript.docx` 自动并入全项目 `.zip` 归档包 `05_IP_and_Paper/` 目录。

## [v0.9.60] - 2026-11-19

### 修复与安全加固 / Fixed & Security Hardening

- **P0 安全止血与工程健康修复**：
  - 修复 `Dockerfile` 第 15 行 `COPY templates static ./` 丢失目录层级问题，改为显式 `COPY templates/ templates/` 与 `COPY static/ static/`，并配置 `INNOFORGE_BIND_HOST=0.0.0.0`；
  - 收紧桌面端默认监听地址为回环 `127.0.0.1`（可通过 `INNOFORGE_BIND_HOST`/`HOST` 覆盖），非回环绑定或设置 `INNOFORGE_ACCESS_TOKEN` 时通过 `build_router_with_token` 强制启用 Bearer / `X-InnoForge-Token` / Cookie 鉴权；
  - `POST /api/backup/export` 默认调用 `Database::scrub_backup_secrets` 脱敏导出快照中的 API Key/Secret/Token（需显式 `?include_secrets=true` 才保留明文）；
  - `src/experiment/sandbox.rs` 接入宿主机代码执行安全门禁，默认禁止直接执行 AI 生成脚本，需人工核对后显式配置 `INNOFORGE_ALLOW_HOST_EXEC=1` 方可运行；
  - 清除 `src/routes/upload.rs` 中的硬编码个人 Windows Python/脚本路径并改为异步 `tokio::process::Command` 跨平台调用；
  - 修复 `src/routes/settings.rs` `update_env_file` 在测试运行期污染仓库 `.env` 的问题，支持 `INNOFORGE_ENV_PATH` 覆盖。

## [v0.9.59] - 2026-11-18

### 新增 / Added

- **期刊论文 LaTeX/Word 双模投稿导出与仿真曲线/BibTeX 自动嵌入（Batch 16）**：新增真实 DOI 学术参考文献 `.bib` 生成器（仅绑定 OpenAlex/CrossRef 已核验 DOI 记录，零编造引用）与基于第 13 步数值仿真序列的纯本地 SVG 曲线渲染器（含坐标轴标注与图例）；新增 `GET /api/ideas/:id/paper/latex-bundle`（打包 `main.tex`、`references.bib` 与 `figures/simulation_curve.svg`）及 `GET /api/ideas/:id/paper/docx`（学术排版 Word `.docx`，置顶防破新颖性安全锁），并在 `idea.html` 补齐双模导出按钮与中英双语词条。 / Added real-DOI `.bib` reference generator, local SVG simulation curve renderer (with axes & legend), `GET /api/ideas/:id/paper/latex-bundle` (`.zip` with `main.tex`, `references.bib`, and SVG figure), `GET /api/ideas/:id/paper/docx` (academic Word `.docx` with novelty lock warning), and export buttons in `idea.html`.
## [v0.9.58] - 2026-11-18

### 新增 / Added

- **多轮审查意见视图漂移检测与禁止反言一致性守卫（Batch 15）**：新增 `oa_drift` 引擎（`src/ai/oa_drift.rs`）读取全量 `oa_rounds` 并比对相邻轮次演化，自动高亮（1）审查员隐含/明确认可的特征与权项、（2）新增对比文件（D3/D4）与新增驳回理由、（3）禁止反言与历史口径一致性红线；新增 `GET /api/oa/:case_id/rounds/diff` 路由并在 OA 分析/答复书生成链路自动注入历史一致性约束；`office_action_response.html` 上线「第1轮 → 第2轮 → 驳回/复审」多轮演化时间线与三段式漂移面板及中英双语词条。 / Added `oa_drift` cross-round OA view drift & estoppel consistency guard (`GET /api/oa/:case_id/rounds/diff`), automatic historical constraint injection during response generation, and multi-round evolution timeline & diff panel in `office_action_response.html`.

## [v0.9.55] - 2026-11-18

### 新增 / Added

- **权利要求树可视化编辑器与专利法第26条第4款自检工作台（Batch 12）**：新增 `claim_validator` 引擎，实现多项从属引用多项从属、前序/正文“所述XX”缺少引用基础、自引用/向后引用等确定性语法校验，并结合 `v25` `chunks_fts` 说明书实施例分块与可选 `ai_client_expert` 核对数值范围与功能限定支撑（第26条第4款）；新增 `POST /api/ideas/:id/claims/validate`、`POST /api/idea/:id/claim-tree` 与 `DELETE /api/idea/:id/claim-tree/:claim_id`，并在 `idea.html` 升级权利要求树为可增删改与一键体检的可视化工作台。 / Added `claim_validator` engine (syntax & antecedent basis checks + `chunks_fts` / optional `ai_client_expert` Art. 26.4 embodiment support validation), `POST /api/ideas/:id/claims/validate`, claim node add/edit/delete routes, and interactive claim tree editor UI in `idea.html`.

## [v0.9.54] - 2026-11-18

### 新增 / Added
- **Batch 11 专利法律状态核验与同族引文图谱联动**：
  - 扩展 `src/search/providers/epo_ops.rs` 解析 `LegalStatus`（`Active`/`Pending`/`Expired`/`Rejected`/`Unknown`）、`family_id` 与前后向引文，支持无 EPO 凭据平稳降级为 `Unknown` 与手动标注；
  - 新增 `GET /api/patent/:id/citation-graph` 与 `POST /api/patent/:id/legal-status`，在专利详情页展示引文与同族列表并在 FTO 看板展示有效/失效徽章。

## [v0.9.53] - 2026-11-18

### 新增 / Added

- **全项目工程包一键 `.zip` 归档与 SQLite `VACUUM INTO` 热备份（Batch 10）**：新增 `GET /api/ideas/:id/archive/zip` 按 5 大标准工程目录（`01_Research_and_FTO` / `02_CAD_and_Mechanics` / `03_Control_and_Simulation` / `04_BOM_and_Delivery` / `05_IP_and_Paper`）全内存流打包项目全套成果；新增 `Database::vacuum_into_backup` / `verify_sqlite_backup` 及 `POST /api/backup/export`、`POST /api/backup/check` 实现零阻塞热备份与完整性校验，前端同步一键导出与一键备份按钮。 / Added 5-folder full project `.zip` archive (`GET /api/ideas/:id/archive/zip`) and SQLite `VACUUM INTO` hot backup & integrity verification (`POST /api/backup/export`, `POST /api/backup/check`).

## [v0.9.52] - 2026-11-18

### 新增 / Added

- **批量 FTO 侵权风险主动扫描与规避设计工作台（Batch 9）**：新增 `fto_scanner` 引擎（`high_red` 全面覆盖 / `warn_yellow` 等同预警 / `safe_green` 缺特征或已失效专利自动标绿，碰撞专利自动生成 3 套含 BOM 成本与性能影响的规避方案）；新增 `POST /api/ideas/:id/fto-scan` 路由与 `idea.html` FTO 红绿灯碰撞看板及一键采纳按钮。 / Added `fto_scanner` batch FTO engine (all-elements & equivalents rules, inactive patent clearance, 3 design-around options), `POST /api/ideas/:id/fto-scan`, and FTO traffic-light dashboard in `idea.html`.

## [v0.9.51] - 2026-11-18

### 新增 / Added

- **多对比文件三维特征矩阵与 OA 修改对照页 Word `.docx` 导出（Batch 8）**：新增 `oa_matrix` 引擎拆解原子特征并定位本案 A33 段落锚点与 D1/D2/D3 公开状态/结合障碍，接入 `POST /api/ai/oa-feature-matrix` 及 OA 页可折叠三维矩阵表；新增 `GET /api/oa/:case_id/export/docx` 生成带红色删除线（`<w:strike/>`）与蓝色下划线（`<w:u w:val="single"/>`）的《权利要求书修改对照页》与三段式《意见陈述书》`.docx`。 / Added `oa_matrix` multi-reference 3D feature comparison engine (`POST /api/ai/oa-feature-matrix`) and `.docx` export with strike/underline revision markup (`GET /api/oa/:case_id/export/docx`).

## [v0.9.50] - 2026-11-18

### 新增 / Added

- **控制系统原型代码生成与闭环响应曲线可视化（Batch 7）**：新增 `control_proto` 模块生成 IEC 61131-3 结构化文本（ST）功能块（含防除零、超限联锁与手自动无扰切换）、多段线性插值标定表与闭环阶跃响应数值仿真（超调量/稳态误差/调节时间）；新增 `POST /api/ideas/:id/control-prototype` 接口及 `idea.html` 基于本地 `Chart.js` 的控制响应曲线可视化与 ST 代码复制面板。 / Added `control_proto` IEC 61131-3 ST generator, piecewise calibration interpolation, closed-loop step simulation, `POST /api/ideas/:id/control-prototype`, and local `Chart.js` curve panel in `idea.html`.

## [v0.9.49] - 2026-11-18

### 新增 / Added

- **离线专利库批量导入提速与工程 BOM Excel 专业导出（Batch 6）**：新增 `batch_import_patents_with_chunks`（单 `BEGIN IMMEDIATE` 事务包裹专利表 + `patents_fts` + 结构化分块 `patent_chunks` + `chunks_fts` 写入与末尾 `optimize` 优化钩子，并接入 `/api/import`）；新增 `GET /api/ideas/:id/delivery-pack/xlsx` 导出三 Sheet 标准 `.xlsx`（工程 BOM 清单 / 电气控制 IO 表 / 样机台架测试验收大纲，含加粗底色表头、冻结首行与自动列宽）及前端「导出 Excel BOM 包」按钮。 / Added transactional `batch_import_patents_with_chunks` with FTS optimize hook and 3-sheet formatted Excel BOM delivery pack export (`GET /api/ideas/:id/delivery-pack/xlsx`).

## [v0.9.48] - 2026-11-18

### 新增 / Added

- **专利附图多模态看图联动与部件标号视觉核对（Batch 5）**：`AiClient` 新增 `chat_with_images`（OpenAI Vision 兼容格式与容灾链），`AppConfig::ai_client_vision` 自动优选商汤 SenseNova / 小米 MiMo / Gemini / Qwen-VL 等视觉通道；新增 `vision_topology` 模块提取附图标号/连接关系/运动干涉与介质未隔离隐患，并与 `part_topology` 说明书文本拓扑交叉核对接入 OA Stage D；新增 `POST /api/ai/vision-figure-check` 接口与 OA 答复页「附图标号与结构核对」按钮（含无视觉模型时的确定性降级）。 / Added multimodal `AiClient::chat_with_images`, `vision_topology` figure-vs-spec designator cross-check wired into OA Stage D, `POST /api/ai/vision-figure-check`, and OA UI button with graceful degradation.

## [v0.9.47] - 2026-11-18

### 修复 / Fixed

- **设置页未配置 Key 模型下拉回退预设与 OA 轮次栏修复**：修复 `settings.html` 在服务商未填 API Key（`status: "not_configured"`）或探测失败时下拉显示「无可用模型」而非回退展示 `AI_PROVIDERS` 预设推荐列表的问题，并修复切回 `custom` 时残留上一服务商 Base URL/Key 链接的问题；修复 `office_action_response.html` 顶部历史轮次栏白底浅字及未选轮次时显示 `"第 {n} 轮"` 占位符的问题。 / Fixed `settings.html` model dropdown falling back to `AI_PROVIDERS` presets when `not_configured`/probe fails and resetting URLs on `custom`; fixed `office_action_response.html` round selector bar dark-theme styling and uninterpolated `{n}` label.

### 新增 / Added

- **OA 答复 Stage D 强模型机理对比与部件拓扑/学术反驳**：新增 `part_topology` 模块提取附图标记与部件连接关系并生成机理差异反驳；识别 OpenAlex 真实 DOI 文献生成学术公知常识反驳；Stage D 接入 60 秒超时强模型对比并经 `output_guard` 逐条校验放行，无 Key 或超时时无损回退确定性扫描。 / Added `part_topology` extraction and academic DOI rebuttal in OA arbitration; wired 60s-timeout expert-model mechanism comparison in Stage D with `output_guard` verification and deterministic fallback.
- **工程 BOM 与期刊草稿双交付包**：新增 `deliverables` 模块并在 `Finalize` 阶段自动落库（`deliverable_bom` / `deliverable_journal_draft`）；`GET /api/idea/:id/report` 新增 `bom_pack` 与 `journal_draft` 导出分支，置顶防破新颖性安全锁警告并绑定检索所得真实 DOI。 / Added engineering BOM pack and journal manuscript draft deliverables persisted in `Finalize` and exposed via `bom_pack` / `journal_draft` report types.
- **特征卡自动生成端点与快慢模型路由闭环**：新增 `POST /api/ideas/:id/feature-cards/generate`（快模型 JSON 解析 + 确定性回退入库）、语义级差异对比与 FreeCAD 建模提示词组装；主管线与 OA 深度生成接入 `ai_client_expert()`，扩展查询与特征提取接入 `ai_client_fast()`。 / Added `POST /api/ideas/:id/feature-cards/generate` with deterministic fallback, CAD prompt builder, and expert/fast AI channel routing.
- **创研台前端最小功能按钮接线**：`idea.html` 报告切换栏新增工程 BOM 交付包与期刊论文草稿切换按钮，特征卡片面板新增「AI 自动提取特征卡」触发按钮及单卡「转 FreeCAD 建模」跳转按钮，并补全中英双语词条。 / Wired BOM pack & journal draft report switchers, auto-extract feature cards button, and per-card "Send to FreeCAD" action in `idea.html` with bilingual i18n keys.
- **特征卡语义对比/CAD 提示词接线与商汤模型池同步**：`feature_cards.rs` 消灭全部 `dead_code`，接入 `?semantic=true` 语义差异对比与 `cad_prompts` 提示词组装；`settings.html` 同步商汤 1.0M 免费模型池。 / Eliminated all `dead_code` in `feature_cards.rs` by wiring `?semantic=true` semantic diff and `cad_prompts` builder; synced SenseTime 1.0M free model pool in `settings.html`.
- **特征卡双卡语义等价对比前端上线**：`idea.html` 特征卡片区新增双卡选择与「语义差异比对」行内展示闭环（接入 `GET /api/feature-cards/diff?a=...&b=...&semantic=true`），同步补全中英双语词条。 / Shipped dual-card semantic equivalence comparison UI in `idea.html` wired to `GET /api/feature-cards/diff?a=...&b=...&semantic=true` with bilingual i18n keys.
- **数据库冷启动迁移进度日志与 MCP 端到端闭环测试**（issue [#67](https://github.com/jsshwqz/innoforge/issues/67) P2.4 & P2.6）：`migrations::run` 在冷启动或升级迁移前后输出中文 Schema 初始化进度与就绪日志；新增 `tests/mcp_e2e_roundtrip.rs` 启动真实 `innoforge-server` 与 `innoforge-mcp` 子进程完成 `initialize` / `notifications/initialized` / `tools/list` / `tools/call`（`patent_search`）stdio JSON-RPC 2.0 端到端闭环验证。 / Added Chinese schema initialization progress/ready logs in `migrations::run` and `tests/mcp_e2e_roundtrip.rs` exercising real `innoforge-mcp` stdio JSON-RPC 2.0 roundtrip against a live `innoforge-server` (issue [#67](https://github.com/jsshwqz/innoforge/issues/67) P2.4 & P2.6).

### 修复 / Fixed

- **OA 载体兼容检测、专利摘要换行与 OpenAlex 倒排索引越界**：`detect_carrier_incompatible` 改从说明书与发明名称提取技术领域而非误读申请人；修复 `structured_patent_excerpt` 预算内零丢弃时末尾多余换行；为 `abstract_from_inverted_index` 增设位置上限防异常大槽位引发 OOM。 / Fixed carrier incompatibility field extraction, trailing newline in `structured_patent_excerpt`, and sparse slot cap in OpenAlex inverted index decoding.

### 重构 / Refactored

- **四大巨石文件模块化拆分**：将 `response_pipeline.rs`、`routes/search.rs`、`routes/ai.rs`、`routes/idea.rs` 分别拆出 `response_pipeline_stage_d.rs`、`routes/search_tail.rs`、`routes/oa_assist.rs`、`routes/idea_ops.rs` 四个子模块，保持零新增不安全字节切片与零生产 `unwrap()/expect()`。 / Split four monolithic modules into focused submodules (`response_pipeline_stage_d.rs`, `search_tail.rs`, `oa_assist.rs`, `idea_ops.rs`) with zero new unsafe byte slicing.
- **第二批三大巨石文件解耦**：完成 `routes/ai.rs`、`ai/patent.rs` 与 `evidence_kernel/amendment_gate.rs` 三块 >2100 行巨石模块拆分，保持零新增不安全字节切片。 / Decoupled the second batch of >2100-line monoliths (`routes/ai.rs`, `ai/patent.rs`, `evidence_kernel/amendment_gate.rs`) with zero new unsafe byte slicing.
- **全仓 >2,000 行巨石模块 100% 清零**：完成 `search/providers/epo_ops.rs`、`routes/idea.rs` 与 `ai/response_pipeline.rs` 拆分，全仓 7 个 >2,000 行巨石文件全部降至 2,000 行以下。 / Eliminated 100% of >2,000-line monoliths across the repository by splitting `search/providers/epo_ops.rs`, `routes/idea.rs`, and `ai/response_pipeline.rs`.

### 新增 / Added（先前批次）

- **RAG 结构化分块 + BM25/向量 RRF 混合检索（DB v25）**（issue [#78](https://github.com/jsshwqz/innoforge/issues/78)）：权利要求按序号（`Claim:N`）、说明书按段落号（`Desc:[0001]`）/章节标题切分打标，无标记回退窗口切分；新增 `chunks_fts` FTS5 词汇索引（CJK bigram 切分，存量数据自动回填）；检索升级为 BM25 + 向量 RRF 融合（k=60），合成夹具单测证明召回率 ≥ 纯向量检索；检索结果引用头透传展示段落标签（`来源: claim / Claim:3`）。
- **OpenAlex 学术文献检索源（免费无 Key）**：在线检索链尾恒登记第四源（SerpAPI → Google Patents XHR → EPO OPS → OpenAlex），专利源全空时提供 2.5 亿+ 篇期刊论文/预印本著录检索——倒排索引还原摘要正文、提取真实 DOI/期刊名/年份/作者；诊断面板如实记账（`openalex` 行）。

### 修复 / Fixed

- **解除 5000 字硬截断（对比分析失真根因）**：`compare_multiple`（旧 6000 字）与 `inventiveness_analysis`（旧 5000 字）废除盲目字符截断，改为**权利要求书 100% 全文保留** + 说明书按相关性选段（实施例 > 技术效果 > 与权利要求特征重叠），超预算被丢弃的段落显式写入「数据完整性提示」——靠后权利要求（往往是保护范围递进的关键条项）不再被整条截掉。

### 新增 / Added（先前批次）

- **AI 服务商模型预设补齐（设置页）**：智谱补 GLM-5.3 / GLM-5.3-Flash（官方现役）；Gemini 换代为 gemini-3.8-flash / gemini-flash-lite-latest（gemini-2.5-flash 系列已停供新用户、gemini-flash-latest 别名退役，摘除失效项）；商汤通道补 GLM-5.3-Flash；通义千问补 Qwen4-Max-Preview / Qwen3.7-Plus。模型下拉本就自动实时查询 `/api/ai/models`，预设仅作探测失败时的回退。
- **首启引导回归 + README「首次使用三步」**（issue [#67](https://github.com/jsshwqz/innoforge/issues/67) P1.1）：E2E 在未配置环境（CI 全新 checkout 形态）强制断言首页「⚠️ AI 未配置」「ℹ️ 在线搜索未配置（可用本地库）」两条横幅出现且可点击直达设置页；已配置的服务器自动降级为 skip，不产生本机假红。README 下载段补首次使用三步（运行 → 设置填 Key → 回首页）。

### 修复 / Fixed

- **CI Tests 假红（端口竞态，v0.9.46 main push 实测）**：黑洞/慢滴测试桩直接 `bind("127.0.0.1:0")` 绕过 `port_alloc` 已发出端口记账——OS 把并行用例刚回收的端口号发给桩，与另一用例的服务器端口相撞，`spawn_test_server_with_timeout` 的预留 assert 假红（PR 上重跑通过、main 上复现的典型竞态）。修复：新增 `tests/common::bind_stub_on_free_port()`（桩走记账分配器 + Windows 保留段自动重试），`stub_hanging_backend` 4 用例迁移到 `spawn_test_server_on_free_port` 预留重试入口（issue [#110](https://github.com/jsshwqz/innoforge/issues/110) 既定纪律：新测试一律用它）。

### 改进 / Improved

- **特征卡片差异比较内存优化（滚动数组）**：`routes/feature_cards.rs` 字符级 LCS 注释一直声称「只保留两行」但实际分配全量 (m+1)×(n+1) 表（5000 字上限下 ≈100MB）；改为真·两行滚动 DP + Hirschberg 分治线性空间重建（O(n) ≈40KB，时间仍 O(m·n)），输出操作序列与旧实现同序；新增 LCS 最优性锁测试与 5000 字近上限测试。
- **i18n 词条补全 99 组**（issue [#67](https://github.com/jsshwqz/innoforge/issues/67)）：OA 多角色会诊 / 质量评估 / 权利要求模拟器 / 证据中心 / 策略推荐 / 一审-二审对比 / 对抗推演 / OA 答复时间线等模板已引用但中英均无定义的键全部补入 `static/i18n.js` 双语（含 {n}/{days}/{count} 插值词条）；复扫 0 缺失、zh/en 两侧 475=475 齐平，英文界面不再回退显示中文或裸键。

---
## [v0.9.46] - 2026-11-14

### 修复 / Fixed

- **静态守卫收口：遍历化 + 双引号拓宽 + i18n 运行时测试**（[#222](https://github.com/jsshwqz/innoforge/pull/222)）：
  - no_english_dialog_literals.rs 的写死 include_str! 8 条清单 → **运行时遍历 templates/**（照 no_case_data_in_repo 范例）+ 交叉断言「发现数 == 实际 *.html 数」防遍历被写死
  - **负向验证真跑还抓出守卫自身盲区**——双引号 `alert("...")` 形态首版不检测，已拓宽（单/双引号假模板均验证红→绿）
  - i18n 运行时测试：加载真实 static/i18n.js（最小桩），缺失键回退 key 本身非 undefined（中英各一次）、真实键中英双语各自渲染、setI18nLang 持久化——6/6 checks
- **测试基建收尾：stub_integration_tests 7 用例迁移到 spawn_test_server_on_free_port**——version_endpoint_with_stub_ai 实测撞跨 binary 端口竞态（前次发版的预留诊断按设计正确响亮失败），迁移消除竞态；dead AI 桩改持有 listener（never-responds 形态）。（[#222](https://github.com/jsshwqz/innoforge/pull/222)）

---
## [v0.9.45] - 2026-11-14

### 新增 / Added

- **Umi-OCR 服务地址可配置（开源阻塞项收口）**：扫描版 PDF/图片 OCR 的 Umi-OCR 地址此前写死 `127.0.0.1:1224`——装在其它机器/端口的用户会以为功能坏了且无任何提示。现可用环境变量 `UMI_OCR_BASE_URL` 覆盖（默认保持出厂 1224 不变），TCP 探测地址从解析后的服务地址**同源推导**（旧写死会在自定义地址下探错对象），错误信息带上实际探测地址与配置指引；`GET /api/settings` 回显解析后的实际值。`docs/API.md` 环境变量表与 README 配置段/已知限制同步。
- **OAuth 半边核对**：开源阻塞项第 1 条（回调地址硬编码）经核对**已在先前的修复中解决**——回调地址自实际监听端口推导、`INNOFORGE_OAUTH_CALLBACK_URL` 可覆盖、启动时自检日志、非默认端口回归测试（本 PR 迁移至 spawn_test_server_on_free_port 新入口）。（[#221](https://github.com/jsshwqz/innoforge/pull/221)）

### 说明

- 单测 2 件：地址解析优先级（env 覆盖/去尾斜杠/空串钳制）与探测地址同源推导（含带路径/无 scheme 形态）。
- 环境变量属部署环境属性 → 选 env 注入点（issue「二选一」），docs/API.md 与 README 均已记录。

---
## [v0.9.44] - 2026-11-14

### 修复 / Fixed

- **AI 后端挂死时降级应答回归测试落地（可选后端断连专项部分收口）**：never-responds 桩（accept 后持有连接永不回复，比 RST 更阴险——只能靠客户端超时脱身）+ AI 指向死桩（`INNOFORGE_AI_HTTP_TIMEOUT_SECS=5` 压超时）→ 断言 2xx + 合法 JSON + 逐角色「立论失败」降级标记 + 60s 内完成，不连接级失败不无限挂起。实测 68s（3 轮 × 5s 超时 + 服务器启动）。（[#220](https://github.com/jsshwqz/innoforge/pull/220)）
- **兜底/裸客户端清零（第 55 号工单守卫拓宽后审计出的 4 处）**：client.rs with_config/clone_with_timeout 两处嵌套兜底链 expect 化（no_proxy 刻意防网关被系统代理劫持；builder 失败属进程级故障）；pipeline/steps/search.rs 搜索步骤客户端 expect 化；settings.rs SerpAPI 余额检查 blocking 裸客户端补 500ms+15s（独立线程挂住会泄漏线程）。（[#220](https://github.com/jsshwqz/innoforge/pull/220)）
- **守卫拓宽三种形态**：短形态 `unwrap_or_else(|_| Client::new())` / 裸 `Client::new()` / `reqwest::blocking::Client::new()` 全部禁（首版只抓 reqwest 全限定形态漏了三种——审计的价值正在于此）。（[#220](https://github.com/jsshwqz/innoforge/pull/220)）

### 说明

- 可选后端断连专项的四项要求对账见 PR 描述：①never-responds 测试在本地完整复现该条件（强于已灭失的部署日志）②回归测试 ✓ ③全出站探测超时审计 ✓（cad v0.9.37、firecrawl/搜索源 15s+500ms、AI 分级 60/180/300、OCR 15s、MCP 60s）④降级语义由 v0.9.37 至 v0.9.40 增量实现，本 PR 为守卫固化。

---
## [v0.9.43] - 2026-11-14

### 修复 / Fixed

- **上游客户端兜底 expect 化（上游客户端兜底收口）**：5 处 `.unwrap_or_else(|_| reqwest::Client::new())` 全部 `.expect(明确失败)`——旧兜底在同场景下一样 panic（`Client::new()` 内部即 `build().expect`），expect 化不新增崩溃面、只提升诚实度；三搜索源客户端补 `connect_timeout(500ms)`（errors.md 第 74 条纪律）；新增静态守卫 `tests/no_silent_client_fallback.rs`（兜底形态必须为空）。（[#217](https://github.com/jsshwqz/innoforge/pull/217)）
- **测试端口预留 + 失败归因诊断（测试端口预留收口）**：`spawn_test_server_with_timeout` spawn 前预留端口（竞态窗口压到毫秒级）、预留失败立即报 `port unavailable`、就绪失败后归因诊断（端口被抢 vs 子进程自亡分别报）；新入口 `spawn_test_server_on_free_port`（预留/重试/诊断收在一处）；负控 A 落 test；OAuth 测试迁移到新入口。（[#217](https://github.com/jsshwqz/innoforge/pull/217)）

---
## [v0.9.42] - 2026-11-12

### 新增 / Added

- **AI 搜索 P3：证据出参 + 结果卡「为什么推荐」折叠行（AI 搜索方向设计稿收官期）**：在线检索结果的每条可携带纯新增键 `evidence`——`sources`（该条命中的源标签，重排后按新序对齐 outcome.results）、`reason`（AI 重排理由，从 score_source 过渡形态独立成键）、`query_variant`（结果来自改写重试时标注所用变体词）。无证据内容的条目不带该键；本地路径与网页回退路径不受影响。前端结果卡新增「为什么推荐」`<details>` 折叠行（默认收起），逐项展示 AI 理由/重试变体/命中源（双语）。（[#215](https://github.com/jsshwqz/innoforge/pull/215)）
- score_source 随之瘦身：重排后只标 `LLM重排`（理由移入 evidence，不再双写）。（[#215](https://github.com/jsshwqz/innoforge/pull/215)）

### 说明

- 设计稿三期的 [D] 段落地，AI 搜索方向设计稿三期软件侧收官；证据数据链：[A] 改写变体 → [B] 五源命中 → [C] 重排理由 → [D] 出参展示。
- 既有出参键逐字不变（evidence 纯新增、空则省略）；本地检索与网页回退结果无此键。

---
## [v0.9.41] - 2026-11-09

### 新增 / Added

- **AI 搜索 P2：LLM 重排 + 推荐理由 + 设置页开关（AI 搜索方向设计稿第二期）**：在线检索有结果且排序方式为相关性/默认时，fast 模型对 ≤20 条候选做相关性判定（0-100 分 + 一句话理由），结果按判定分重排——已判定项排前（同分稳定）、未判定项保持原相对序；每条分数更新并标注 `LLM重排｜{理由}`。**整段弃用纪律**：LLM 输出混入任何清单外的序号/非整数序号 → 整段弃用回退混合分（评分者数错行数 = 分数不可信）。网页回退命中的候选以「非专利著录」标注进入隔离区块，prompt 声明候选内容为不可信数据、内嵌指令一律无视。（[#214](https://github.com/jsshwqz/innoforge/pull/214)）
- **设置页新增「AI 搜索编排」区块**：重排开关（默认开）+ LLM 编排日预算（默认 200，1-10000 可调），新端点 `POST /api/settings/search-agent`（先校验后落库），改完即生效。改写与重排**共享同一日预算**（多 step 合计计数）。（[#214](https://github.com/jsshwqz/innoforge/pull/214)）

### 修复 / Fixed

- **「今日」跨时区错位：日预算窗口偏移 8 小时**（复盘 errors.md 第 77 条）：ai_cost_ledger 的 timestamp 以 UTC 写入，预算比较却用本地日期——本地凌晨 0-8 点写入的记录 date 到昨天，永远不计入当日预算。现两侧统一本地时区（`date(timestamp, 'localtime') = date('now','localtime')`）。P1 深夜单测在跨午夜窗口内暴露（白天全绿的时区类缺陷的唯一暴露形态）。（[#214](https://github.com/jsshwqz/innoforge/pull/214)）

### 说明

- 复盘入 `docs/errors.md` 第 77 条：凡「今日/本月」统计，存储时区与比较时区必须显式一致；时区类缺陷只在日期跨界窗口暴露。
- LLM 全挂/超时/输出破损时行为与 v0.9.40 逐字一致（设计稿硬验收延续）；重排与改写共享 20s 单调用超时与 35s 链路预算门。
- 用户显式选「最新/最早」排序时跳过重排——显式排序优先于 AI。

---
## [v0.9.40] - 2026-11-08

### 修复 / Fixed

- **查询改写调用补 20s 专属超时（v0.9.39 热修）**：改写是检索链内嵌的编排步骤，此前继承 AiClient 默认 300s 超时（OA 分析级预算）——网关慢时 0 命中搜索被改写步骤卡到 5 分钟（烟测实测 150s 无响应）。现 tokio::time::timeout(20s) 包裹（设计稿 ≤25s 预算），超时记 attempts 后走原降级链，全链 23.7s 收敛。（[#213](https://github.com/jsshwqz/innoforge/pull/213)）

### 说明

- 复盘入 \`docs/errors.md\` 第 76 条：检索链内嵌的每一步都要有自己的预算常量；「发版后真实环境烟测」再次在单测全绿的情况下抓到端到端缺陷。
- 本版不含其他变更，仅热修上版编排超时。

---
## [v0.9.39] - 2026-11-08

### 新增 / Added

- **AI 搜索 P1：查询改写 + 意图路由（AI 搜索方向设计稿拍板后首期）**：在线专利链 0 命中时，fast 模型一次性改写出 ≤3 个检索变体（意图判定：关键词/申请人/发明人/专利号），用第一变体**重试一次**链路——改写偏离原意的风险用「主查询恒为用户原词、LLM 只贡献变体」锁死；解析失败/预算用尽/超时记 attempts 后走原降级链，**LLM 全挂时行为与 v0.9.38 逐字一致**（设计稿硬验收）。日预算 200 次/日（复用 ai_cost_ledger 记账，超限当日记 Skipped）；诊断面板新增 \`query_rewrite\` 行。（[#212](https://github.com/jsshwqz/innoforge/pull/212)）

### 修复 / Fixed

- **Windows 保留端口段漂移导致的集成测试结构性假红**：Hyper-V/WSL 动态排除范围重启后漂移，实测 3911-4010 整段保留，OAuth 集成测试硬编码的 3921 落入段内、bind 报 10013 服务器直接退出、30s 超时假红。现测试端口现场探测（扫宽 +2000，bind 即排除段检测）。本机病灶环境实测 31s 假红 → 3.3s 通过。（[#212](https://github.com/jsshwqz/innoforge/pull/212)）

### 说明

- 复盘入 \`docs/errors.md\` 第 75 条：①测试/运维里凡指定本地端口必须现场探测且窗口 ≥2000（保留段是成块 100 端口）；②Windows 保留段漂移是重启级事件；③bind 10013 先查 \`netsh ... excludedportrange\` 再查防火墙。
- P1 范围与设计稿一致：[B]/[C]/[D] 段分别在 P2/P3 落地；本版 [A] 已含意图判定的记账（意图路由的源裁剪留 P2 与重排开关同批）。

---
## [v0.9.38] - 2026-11-08

### 新增 / Added

- **在线专利链 0 命中 → Firecrawl 网页搜索回退（带来源标注）**：SerpAPI / Google Patents XHR / EPO OPS 三源全空时，自动回退 Firecrawl 网页搜索（key 经 `FIRECRAWL_API_KEY` 环境变量配置，未配置则 attempts 记 Skipped、行为与旧版一致）。结果以**纯新增顶层键 `web_results`** 交付（title/snippet/url），`patents` 恒为空数组——网页命中**不伪装成专利著录**，前端渲染独立「网页搜索结果」区块（外链新窗口 + 每行域名与完整 URL 来源标注）。诊断面板新增 `firecrawl_web` 源行，attempts 三态如实记账。触发点刻意**不进并行链**（链上第四源=每次搜索都烧付费配额）；中文查询自动追加「专利」、英文追加 "patent"。（[#210](https://github.com/jsshwqz/innoforge/pull/210)）

### 说明

- 真实 key 端到端烟测：专利链全 0（serpapi 上游改版 + XHR 限流）→ 8 条高度相关网页命中，端到端 5.3s；离线单测 8 件（官方响应形状解析/缺 URL 行跳过/429→Quota、401→Auth/传输故障→Network/非 JSON→Parse/请求体转义）+ 路由出参形状锁（patents 恒空、hint/cooldowns 空则省略）。
- 网页内容属外部不可信输入：当前回退路径不把网页正文喂给任何 AI prompt（仅搜索页展示摘要）；未来并入 AI 上下文前必须做边界隔离（provider 模块头已声明纪律）。
- `docs/API-CONTRACTS.md` 随代码重新生成（行号漂移 + §22 说明）。

---
## [v0.9.37] - 2026-11-08

### 修复 / Fixed

- **CAD 探活无连接超时，设置页每次白等 2 秒**：探活 client 只设 120s 总超时——系统代理环境下对死端口的连接悬挂 ~2s（NO_PROXY 对 IP 字面量匹配不可信赖），设置页每次加载的 `/api/cad/status` 都以慢响应骚扰前端。现 client 设 500ms 连接超时（环回/局域网足够）+ 探活单请求 3s 上限，实测 10 连测稳定 ~0.5s。（[#209](https://github.com/jsshwqz/innoforge/pull/209)）
- **E2E 按钮 sweep 把客户端中断当服务端故障（CI 假失败根治）**：`net::ERR_ABORTED` 是导航/关页掐断在途请求的客户端生命周期信号，根本没到服务端，不携带健康信号；sweep 收集器此前照单计红，CI 三撞两次、每次重跑 ~16 分钟。现跳过 ERR_ABORTED 条目（依据入注释），服务端真实故障仍由 5xx 桶与 console 错误桶捕获。病灶机器（探活 2s）上全量 E2E 连跑两遍 87/87 PASSED。（[#209](https://github.com/jsshwqz/innoforge/pull/209)）

### 说明

- 复盘入 `docs/errors.md` 第 74 条：探活端点必须显式设连接超时（总超时防「对端慢」，防不了「连不上时的悬挂」）；E2E 断言收集器要区分服务端信号与客户端生命周期信号，混计把测试变成时序彩票。

---
## [v0.9.36] - 2026-11-07

### 修复 / Fixed

- **特征静默丢弃升级为产物内显式提示**：Stage A 的 verbatim 校验丢弃特征时原先只写日志，答复书**结构性缺少**对应论证段而用户无从察觉（审查基准权利要求接线缺陷曾因此潜伏，见 v0.9.34）。现被丢弃的表述以显式警告进入产物正文（条数 + 逐条预览 + 人工核对要求），置于材料完整性提示之后、论证正文之前；无丢弃不占版面。（[#207](https://github.com/jsshwqz/innoforge/pull/207)）

### 说明

- 本项是 docs/errors.md 第 72 条「预防②」（丢弃类校验只留日志＝产物层面什么都没发生；结构性缺失必须转化为产物内显式提示）的落地实现，主线上实测验证过其必要性。
- 负控三件：有丢弃必提示且列名、超 60 字条目截断加省略号、无丢弃不出现提示；stage_e 集成负控校验提示位置（材料提示之后、论证之前）。

---
## [v0.9.35] - 2026-11-07

### 修复 / Fixed

- **复审请求书效果对照引文半句截断**：效果对照段的驳回决定引文窗口按「命中点后固定 60 字」硬切，会切在句中（实测「公开了流量传」半句残词进了正式文书）；下游的句边界截断函数只在**超长**时生效，兜不住这种"短而残"的窗口——先切窗、后截断的顺序错误。现窗口末尾优先延伸到句尾（通配模式 120 字 / 固定模式 150 字内找最近的。／；边界），无边界才退回硬窗口＋省略号；两条取窗路径同修，负控断言引文必以句号收尾。（[#206](https://github.com/jsshwqz/innoforge/pull/206)）

### 说明

- 复盘入 `docs/errors.md` 第 73 条：边界处理必须发生在**取窗时**，不能指望下游截断函数兜底——它只防御超长，不防御残缺。同一函数被两处调用时，两处取窗逻辑都要核对（本次两路径同病）。

---
## [v0.9.34] - 2026-11-07

### 修复 / Fixed

- **复审答复书静默丢弃「复审前修改新增」的区别特征**：驳回决定针对申请人提交审查基准日修改后的权利要求作认定，但复审请求书生成管线做特征 verbatim 校验时，回退基准用的是**原始申请**权利要求——复审前修改新增的特征在原始申请里不存在，被逐字校验静默丢弃（仅日志 warn，产物零告警），答复书恰好漏掉最核心的逐项论证（复审在办案件实测稳定复现：同一特征每版必缺）。现把请求携带的审查基准权利要求文本（`current_claims`，修改稿核验门同款字段）以最高优先级接入生成管线，基准优先级：CaseInput 自带 > 审查基准（current_claims）> 原始申请补位。（[#205](https://github.com/jsshwqz/innoforge/pull/205)）

### 说明

- 复盘入 `docs/errors.md` 第 72 条：`current_claims` 是「只接了一半」的字段——修改稿核验门用它、生成管线不用它；与在线搜索排序/分页参数假接线、自定义网关探测硬堵两案同族。新字段接入时必须枚举其全部消费点。
- 丢弃类校验的教训：只 `tracing::warn` 的静默丢弃在产物层面等于什么都没发生；结构性缺失必须转化为产物内的显式提示（响亮失败），否则用户拿到的稿子缺什么无从知晓。

---
## [v0.9.33] - 2026-11-06

### 修复 / Fixed

- **复审答复书把驳回决定勾选表的空白项当成法律依据**：驳回决定首页是候选法条勾选表，每个候选项都印成完整句子留在 OCR 文本里，未勾选的也在；旧的法条提取对全文所有法条样式一律收走，导致答复书把 15 条从未适用的依据列给用户（真实案件实测，实际实体依据只有专利法第22条第3款一条）。现只认「本案适用」语句：同句点名具体权利要求编号（「权利要求1-4不具备…创造性」），或属决定主文/复审救济告知。三种模板变体（「申请不符合…」「权利要求不符合…」「权利要求不具备…规定的新颖性」）均由负控锁死。（[#203](https://github.com/jsshwqz/innoforge/pull/203)）
- **复审请求书文末缺「提交前清单」**：该固定清单文案早已定稿并配了常量存在性测试，但从未拼进产物（`allow(dead_code)` 自陈「接线到提交动作前暂未被引用」），属文案到位、动作缺位的假交付。现已接线，并加双向负控（复审必有 8 项 / 普通 OA 答复必无）。（[#203](https://github.com/jsshwqz/innoforge/pull/203)）

### 说明

- 漏收侧的兜底：若理由正文只用「该权利要求不具备…」而不带编号，该条会被漏收，但会触发答复书显式告警「实体条款未在现有文本中识别，需人工核对」——响亮失败优于静默给出错误清单。
- 复盘入 `docs/errors.md` 第 71 条：区分模板 boilerplate 与实际认定，判据要抓「泛指 vs 特指」的结构差异，逐个关键词加白名单会被下一个模板变体绕过。

---
## [v0.9.32] - 2026-11-06

### 修复 / Fixed

- **自定义网关无法「查询可用模型」（假接线第二例）**：设置页选「自定义」后点「查询可用模型」必失败，只能手输模型名，网关上新增/更新的模型永远感知不到——而网关 `/v1/models` 实测可回数十个模型。两层各堵一处：前端对 custom 硬拦截「不支持自动查询」直接拒绝；后端单源模式只认 `KNOWN_AI_PROVIDERS` 硬编码表，`provider=custom` 恒返回 `not_found`（讽刺的是多源模式早已支持 Custom 探测——同一能力两处实现只修了一处）。现 `provider=custom` 探测配置的 base_url + Key 并返回实时列表；前端仅在探测失败/空时退回手输框，手输名已在列表中则自动选中（[#201](https://github.com/jsshwqz/innoforge/pull/201)）。

### 说明

- 复盘入 `docs/errors.md`（第 70 条）：同一能力有多个调用路径时修复必须枚举所有路径；前端「不支持 X」硬拦截要定期对照后端真实能力复查。
- 本机实测：`provider=custom` 返回 63 个实时模型（随网关动态变化）；设置页探测失败时自动落回手动输入。

---
## [v0.9.31] - 2026-11-05

### 修复 / Fixed

- **在线搜索排序控件无效（假接线）**：「排序方式」下拉（相关度/最新/最早）在在线模式下切了没反应——请求参数传到了 `SearchQuery`，但在线胜出分支从不消费 `sort_by`，结果永远被混合分降序钉死。现 new/old 本地按申请日重排、relevance 保持现状，排序控件真实生效（[#199](https://github.com/jsshwqz/innoforge/pull/199)）。
- **每页条数不受约束（假接线）**：设「每页 20/50 条」永远只回 10 条——SerpAPI 引擎每页固定 10，旧实现完全不消费 `page_size`。现按请求值聚合上游页（封顶 5 页=50 条），「用户页↔上游页」不重叠映射；响应 `page_size` 报真实交付口径，前端翻页数学自动对齐。实测每页 20 时第 1 页 13 条、第 2 页 9 条、跨页 0 重叠（此前恒 ≤2 条）。后续页失败/空即停、如实少给不伪造；免费源不可翻页仍为 10 条/页（[#199](https://github.com/jsshwqz/innoforge/pull/199)）。

### 说明

- 配额提示：每页 20 = 每次检索 2 发上游请求；额度耗尽自动走既有 429→降级链，行为不变。
- 复盘入 `docs/errors.md`（第 69 条）：前端控件与后端消费之间必须有「改这个值→结果真的变」的断言，形状锁不等于语义锁。

---
## [v0.9.30] - 2026-11-05

### 修复 / Fixed

- **在线搜索横幅误导**：SerpAPI 正常供页时，顶层却显示免费直抓源「不支持翻页已跳过…去设置」的黄色告警——跳过源的提示经 `SearchOutcome::hint()` 泄漏成横幅。现跳过原因只进诊断面板（`error`），`hint` 恒 None（沿用熔断冷却的既有纪律），横幅只在实际参与结果的路径出问题时出现（[#197](https://github.com/jsshwqz/innoforge/pull/197)）。
- **长句搜索每页召回过狠**：中文长句核心词门禁要求命中 ≥2，把只中「润滑」或只中「测温」的域内相关专利整页杀掉（上游 10 条只放 2 条，观感「67 条却每页只有 2 条」）。放宽为命中 ≥1 即放行（上游已按整句排序）；0 命中噪声仍由分数门槛拦截（[#197](https://github.com/jsshwqz/innoforge/pull/197)）。
---
## [v0.9.29] - 2026-11-05

### 修复 / Fixed

- **搜索结果渲染必失败（v0.9.28 回归）**：任何搜索都显示「搜索失败: Cannot access 'patents' before initialization」。[PR #193](https://github.com/jsshwqz/innoforge/pull/193) 引入的上游命中注记在 `patents` 变量声明之前引用了它（TDZ 暂时性死区），`renderResults` 每次执行必抛错。改从 `data.patents` 直接取本页条数（[#195](https://github.com/jsshwqz/innoforge/pull/195)）。

### 说明

- 复盘已入 `docs/errors.md`（第 67 条）：模板内联 JS 的 TDZ 属运行时错误，语法扫描/静态守卫/既有 e2e 均覆盖不到渲染路径——**凡改渲染/数据流逻辑，验收必须在真实浏览器点到底**。本条即因此发布补丁版。

---
## [v0.9.28] - 2026-11-05

### 修复 / Fixed

- **中文长句搜索恒空命中**：自然语言长短语（如「一种带测温功能的润滑油嘴」）在上游实际命中数十篇专利的情况下显示 0 条。根因是相关性打分的词级匹配依赖空格分词，中文长句恒为 0 分，字对统计的分母又被「一种 / 带 / 功能的」等专利模板词稀释，得分恒低于放行门槛被整页过滤。现自动剥离专利模板停用词并提取核心技术单元（如「测温」「润滑油嘴」）参与词级匹配与门禁放行；本地检索同步支持按核心词多词 OR（[#191](https://github.com/jsshwqz/innoforge/pull/191)）。
- **在线搜索翻页一直重复**：免费直抓源（Google Patents XHR）不支持翻页，旧行为在第 2 页起把第 1 页内容伪装成当前页返回（仅挂提示），翻页永远看到同样几条；且 total 恒报上游总数（如 67），与每页实际可展示数错位（「67 条却只有 2 条」）。现该源在第 2 页起直接跳过并如实提示（零出网、绝不伪造分页内容）；响应按胜出源的翻页能力分档报告 total，另附 `upstream_total` 供前端展示「上游共命中 N 条，本页 M 条通过相关性过滤」；前端翻页改用后端如实返回的每页条数（[#192](https://github.com/jsshwqz/innoforge/pull/192)、[#193](https://github.com/jsshwqz/innoforge/pull/193)）。

### 说明

- 配置运维提示：配置了多个 SerpAPI Key 时，其中一个失效会导致轮询撞上即整源熔断 15 分钟（表现为在线搜索只剩不能翻页的免费直抓源）。可在设置页移除失效 Key，或到 [serpapi.com/manage-api-key](https://serpapi.com/manage-api-key) 换新。

---
## [v0.9.27] - 2026-11-04

### 安全修复 / Security

- **案件数据一票否决禁词表外置化彻底脱敏**：守卫源码与规约中不再存放任何真实姓名/拼音/公开号/发文序号字面量（含字符数组、分段拼接等可还原形式）；禁词表改从本地外置文件 `~/.config/innoforge/privacy-terms.txt` 或环境变量 `INNOFORGE_PRIVACY_TERMS` 动态加载，绝不入库；未配置本地表时只打印提示、保留长句摘要（SHA-256 digest）守卫、申请号/公开号形状正则与路径级扫描，不静默跳过（[#185](https://github.com/jsshwqz/innoforge/pull/185)）。

### 工程整理 / Maintenance

- **根目录只留用户与构建入口**：开发脚本收敛进 `scripts/`（模板校验、E2E、dev.bat），手工排查脚本进 `scripts/manual/`，`tools/` 只留被文档引用的用户工具；同步 CI、pre-commit、PR 模板与 AGENTS/CLAUDE/README 路径引用；新增 `tests/repo_root_layout.rs` 根目录白名单守卫（含负控）——根目录出现未登记条目 CI 直接红（[#186](https://github.com/jsshwqz/innoforge/pull/186)）。

---
## [v0.9.26] - 2026-11-03

### 修复 / Fixed

- **报告/分析强制中文输出**：AI 生成的报告与分析 prompt 未约束语言，输入英文材料时跟着漂英文；现三处结构化结论报告/讨论总结 prompt 要求全文中文撰写（专利号、专业术语、化学式可保留原文）（[#182](https://github.com/jsshwqz/innoforge/pull/182)）。
- **CN 专利 enrich 补更新中文标题**：enrich 路径更新了摘要/权利要求/说明书却漏了标题；现以 `lang=zh` 抓取详情，标题含 CJK 时覆盖（[#182](https://github.com/jsshwqz/innoforge/pull/182)）。
- **搜索结果列表中文标题优先命中与异步自愈**：本地库已有 CJK 标题时不再被在线英文标题冲刷覆盖；新增 `POST /api/patent/resolve-chinese-titles` 批量拉取官方中文标题并回写，前端渲染后静默替换（[#183](https://github.com/jsshwqz/innoforge/pull/183)）。

### 文档 / Docs

- **README 首屏还给用户**：一句话定位 + 版本徽章 + 三步开始 + 文档入口；整顿令入口移到「贡献」节，机器守卫不削弱（[#181](https://github.com/jsshwqz/innoforge/pull/181)）。

---
## [v0.9.25] - 2026-11-03

### 修复 / Fixed

- **契约生成器漏抓多方法路由的第二个处理函数**：同一 `.route(...)` 上挂 `GET+POST` 的 5 条路由（`research-state` / `feature-cards` / `memory` / `collections` / `patents/:id/tags`）之前只解析第一个 handler，第二个方法的请求体与字段被静默漏掉。现在按方法收集整条 handler 链、分别解析，总表列出全部处理函数与源码行；解析的 (method, handler) 组合 132→137（[#178](https://github.com/jsshwqz/innoforge/pull/178)）。

### 新增 / Added

- **答复页自动回填「现行权利要求书」**：按专利号查到库内专利后，若该输入框为空且专利记录带 `claims`，自动回填并触发现有草稿保存；已手填内容不覆盖。这样核验门的「删限定＝扩大保护范围」方向默认就能跑，而不是恒为 `broadening_checked=false`（[#179](https://github.com/jsshwqz/innoforge/pull/179)）。
- **API 文档补齐 132/132 条 `/api` 路由**：新增 27 条端点说明（搜索导出/向量检索、专利外部抓取/法律状态/PDF/图片代理、上传、AI 分析与成本、创意内核报告/对话记忆），`docs/API.md` 的覆盖说明改为 132/132；字段级契约继续由 `docs/API-CONTRACTS.md` 生成并守卫（[#178](https://github.com/jsshwqz/innoforge/pull/178)）。

### 说明

[#159](https://github.com/jsshwqz/innoforge/issues/159) 的判据（v0.9.21 起在门里）与产品侧输入（本版回填）现已接上；当用户查不到专利、只能手贴时，仍可在同一输入框填写，不填则产物明确标注「修改稿扩范围方向未核验」。

---
## [v0.9.24] - 2026-11-02

### 新增 / Added

- **逐端点的字段级契约自动生成**：`scripts/gen_api_contracts.js` 从路由声明与处理函数源码生成 `docs/API-CONTRACTS.md`——132 条 `/api` 路由逐条给出路径参数、请求体/查询类型（能解析到 `struct` 时列出字段、serde 重命名与是否可省略）、响应类型；对 `Json<serde_json::Value>` 端点静态抽取函数体实际读取的键与 `json!` 返回的顶层键。抽不到的一律写明「未抽取到」，不拿空白冒充「没有」。新增 `tests/api_contracts_up_to_date.rs` 用同一脚本的 `--check` 模式比对，代码改了没重跑生成器就红（[#176](https://github.com/jsshwqz/innoforge/pull/176)）。
- `docs/API-ROUTES.md`、`docs/API-CONTRACTS.md`、`docs/API.md` 三份文件在顶部互相写明分工：清单回答「有哪些端点」，契约回答「收什么、回什么」，`API.md` 写语义与示例。

---
## [v0.9.23] - 2026-11-02

### 修复 / Fixed

- **核验门差额拆成两个数**：`unsupported - marked` 不再一律解释成「同位置重叠合并」；新增 `merged_count` / `unlocated_count`，横幅分开说，不变量 `marked + merged + unlocated == unsupported`（[#170](https://github.com/jsshwqz/innoforge/pull/170)）。
- **两条守卫自身不再假绿**：缺 node 时 `inline_scripts_parse` 从「跳过后 ok」改为 fail closed，失败消息给模板内行号 + node 的 SyntaxError 原文；隐私长句守卫补上可自证的阳性对照（植入自造摘要必须被抓到、空集合必须 0），并断言摘要条数与常量数组一致（[#171](https://github.com/jsshwqz/innoforge/pull/171)）。
- **WAL 下补 `synchronous=NORMAL`**；新增「单 worker 上直接同步写会卡住 runtime、`spawn_blocking` 不会」的对照测试（[#173](https://github.com/jsshwqz/innoforge/pull/173)）。

### 新增 / Added

- **引文锚点三元组核验**：`[D1:权利要求2]` / `[D1:第0035段]` 按 `(doc, kind, number)` 精确匹配，数字按数值比较，`unparsed` 与 `unverified` 分开统计；把「数字包含」那套假绿设计钉成回归用例。答复书里检出锚点时挂可见说明，meta 增四项（[#172](https://github.com/jsshwqz/innoforge/pull/172)）。
- **路由清单自动生成 + 漂移守卫**：141 条路由（132 API + 9 页面）由 `scripts/gen_route_inventory.js` 生成到 `docs/API-ROUTES.md`，`tests/route_inventory_up_to_date.rs` 逐条比对（[#174](https://github.com/jsshwqz/innoforge/pull/174)）。

### 说明

锚点的生产接线（逐条核对）依赖检索分块的 `section_tag`（[#78](https://github.com/jsshwqz/innoforge/issues/78) 冻结中）；当前只报「引用了 N 处锚点、无法核对」。

---
## [v0.9.22] - 2026-11-01

### 修复 / Fixed

- **AI 端点入参校验失败返回 400**：12 个端点不再以 200 + error 载荷返回，状态码可用于监控（[#149](https://github.com/jsshwqz/innoforge/pull/149)）。
- **测试端口分配**：三处 `free_port()` 收敛成一份进程级分配器（发出的端口记账、撞号再取），消掉"并行用例互相抢端口"这一类假红；外部进程抢占仍需调用方兜底（[#168](https://github.com/jsshwqz/innoforge/pull/168)）。

### 新增 / Added

- **OA 页可粘贴「现行权利要求书」**：随答复书请求带上 `current_claims`，让 v0.9.21 落地的"删限定＝扩大保护范围"校验真正有输入；不填时产物里仍标注"扩范围方向未核验"（[#167](https://github.com/jsshwqz/innoforge/pull/167)）。

---
## [v0.9.21] - 2026-10-31

### 修复 / Fixed

- **修改稿核验门：四处口径修正（合并后 `amendment_gate` 单元 38 例全绿）**
  - 「本次修改系将权2并入权1」这类**修改动作叙述句**不再被当技术特征逐字核验（[#155](https://github.com/jsshwqz/innoforge/pull/155)）。
  - **没核验不再报"可交"**：「未定位到修改稿 / 缺原始文本 / 抽出 0 个特征」三种状态一律 `submission_ready=false`；声明"不修改"的整节不再被当修改稿核验（[#161](https://github.com/jsshwqz/innoforge/pull/161)）。
  - **门对自己的产出负责**：重跑前先剥掉自身插入的标注与阻断/说明横幅——真实产物实测"一处零命中变两处（28→56）"消失；横幅把「特征句条数」与「正文标注处数」分开报，读者能数得出来（[#162](https://github.com/jsshwqz/innoforge/pull/162)）。
  - **扩范围方向也查**：新增 `current_claims` 入参，拿「审查所针对的那版权项」当基准，删掉/改写现权项的限定＝扩大保护范围，直接判 `degraded`；缺该输入时把「未核验」写进产物（`broadening_checked=false` + 可见说明），不再静默只查单向（[#159](https://github.com/jsshwqz/innoforge/issues/159)）。
  - **括号编号** `（3）一种…` 的修改稿不再被误判为"无修改稿"而整节跳过（[#163](https://github.com/jsshwqz/innoforge/pull/163)）。
- **信头五项回填**：认得「驳回决定发文日」这类带文档限定语的字段标签，同一字段不再被补插成两行、两种日期形态（[#157](https://github.com/jsshwqz/innoforge/pull/157)）。
- **数据库迁移**：跨进程竞态护栏——`BEGIN IMMEDIATE` + 逐语句幂等容忍 + 版本不回退（[#147](https://github.com/jsshwqz/innoforge/pull/147)）。
- **首页**：AI 横幅按实际 provider 派生；/oa-response 在首页有入口（[#154](https://github.com/jsshwqz/innoforge/pull/154)）。
- **测试基建**：端口负控改为「取样到抢中为止」，消除并行用例抢走端口导致的假红（[#164](https://github.com/jsshwqz/innoforge/pull/164)）。

### 新增 / Added

- `/api/search` 逐项 `matched_fields`：每条结果给出实际命中的列（[#153](https://github.com/jsshwqz/innoforge/pull/153)）。

### 变更 / Changed

- `meta` 事件新增 `amendment_marked`（正文实际标注处数），与 `amendment_unsupported`（特征句条数）并列；两者不等时横幅说明"同一位置重叠的命中合并为一处"。
- `submission_ready` 语义收紧：只有 `verified` 为真；三种未核验状态一律为假。

---
## [v0.9.20] - 2026-10-25

### 修复 / Fixed

- **流式终止语义修正（M2-A）**：答复书 SSE 流不再以固定 180s 总超时截断，改为首内容截止期（防空 role 帧欺骗）；无 `[DONE]` 截断必发 `[ERROR]` 事件，四种终止路径全覆盖。
- **空文本事实核查显式失败（M2-B）**：`check_oa_analysis` 空输入不再默认 100 分（假绿），改判 0 分 + 无内容警告。
- **答复书来源标记三态可见（M2-C）**：meta 事件走 SSE `event:meta`（前端安全跳过未知事件），正文不再泄漏来源元数据到导出/DOCX；deep 自检失败不丢主分析、分析超时 env 接线、零宽空白清理。
- **事实核查门禁误伤修复（C2/C12）**：检测前剥离引述段与自报告段，避免对复述审查员观点的结构性误判。
- **后端真相性三件（R30）**：详情路由兜底、平台路径测试可移植、构建期 commit 解耦。

### 新增 / Added

- **M2-E 回归脚本**（`scripts/m2_regression.sh`）：release 构建 + 3000 端口隔离启动 + SSE 分析捕获 + fact_check/anchor_rate/quote_count 指标 + 幂等可重跑，合成夹具零案件数据。

### 文档 / Docs

- 方向冻结令写入 AGENTS.md（§〇）；旧计划归档至 `docs/plans/archive/`；再对齐复核稿合并。

---
## [Unreleased]

## [v0.9.61] - 2026-11-19

### 增强 / Enhanced

- **Batch 11 / 12 / 15 / 16 四大实审补强**：
  - **Batch 11**：`/api/patent/:id/legal-status` 补挂 `PATCH` 别名；增强 Google Patents / SerpAPI 法律事件解析回填并与 FTO 失效自动标绿联动；
  - **Batch 12**：新增 `PUT /api/ideas/:id/claims` 权利要求树事务性批量保存接口；`claim_validator` 新增「独立权利要求主题名称与发明名称一致性」(`SYNTAX_TITLE_MISMATCH`) 及「纯功能性限定无结构/算法实施例支撑」(`ART26_4_PURE_FUNCTIONAL`) 自检；
  - **Batch 15**：将 `oa_drift` 禁止反悔一致性冲突校验（`detect_estoppel_conflicts` / `check_estoppel_consistency`）接入提交前 `pre_submission_check` 硬拦截与流式答复元信息；
  - **Batch 16**：`GET /api/ideas/:id/paper/latex-bundle` 支持 `?template=ctexart|ieee|elsevier` 中文工程核心期刊/英文 IEEE 模板切换（中文内容默认 `ctexart`），并将 `main.tex`、`references.bib`、`simulation_curve.svg` 与 `paper_manuscript.docx` 自动并入全项目 `.zip` 归档包 `05_IP_and_Paper/` 目录。

## [v0.9.60] - 2026-11-19

### 修复与安全加固 / Fixed & Security Hardening

- **P0 安全止血与工程健康修复**：
  - 修复 `Dockerfile` 第 15 行 `COPY templates static ./` 丢失目录层级问题，改为显式 `COPY templates/ templates/` 与 `COPY static/ static/`，并配置 `INNOFORGE_BIND_HOST=0.0.0.0`；
  - 收紧桌面端默认监听地址为回环 `127.0.0.1`（可通过 `INNOFORGE_BIND_HOST`/`HOST` 覆盖），非回环绑定或设置 `INNOFORGE_ACCESS_TOKEN` 时通过 `build_router_with_token` 强制启用 Bearer / `X-InnoForge-Token` / Cookie 鉴权；
  - `POST /api/backup/export` 默认调用 `Database::scrub_backup_secrets` 脱敏导出快照中的 API Key/Secret/Token（需显式 `?include_secrets=true` 才保留明文）；
  - `src/experiment/sandbox.rs` 接入宿主机代码执行安全门禁，默认禁止直接执行 AI 生成脚本，需人工核对后显式配置 `INNOFORGE_ALLOW_HOST_EXEC=1` 方可运行；
  - 清除 `src/routes/upload.rs` 中的硬编码个人 Windows Python/脚本路径并改为异步 `tokio::process::Command` 跨平台调用；
  - 修复 `src/routes/settings.rs` `update_env_file` 在测试运行期污染仓库 `.env` 的问题，支持 `INNOFORGE_ENV_PATH` 覆盖。

## [v0.9.59] - 2026-11-18

### 新增 / Added

- **期刊论文 LaTeX/Word 双模投稿导出与仿真曲线/BibTeX 自动嵌入（Batch 16）**：新增真实 DOI 学术参考文献 `.bib` 生成器（仅绑定 OpenAlex/CrossRef 已核验 DOI 记录，零编造引用）与基于第 13 步数值仿真序列的纯本地 SVG 曲线渲染器（含坐标轴标注与图例）；新增 `GET /api/ideas/:id/paper/latex-bundle`（打包 `main.tex`、`references.bib` 与 `figures/simulation_curve.svg`）及 `GET /api/ideas/:id/paper/docx`（学术排版 Word `.docx`，置顶防破新颖性安全锁），并在 `idea.html` 补齐双模导出按钮与中英双语词条。 / Added real-DOI `.bib` reference generator, local SVG simulation curve renderer (with axes & legend), `GET /api/ideas/:id/paper/latex-bundle` (`.zip` with `main.tex`, `references.bib`, and SVG figure), `GET /api/ideas/:id/paper/docx` (academic Word `.docx` with novelty lock warning), and export buttons in `idea.html`.
## [v0.9.58] - 2026-11-18

### 新增 / Added

- **多轮审查意见视图漂移检测与禁止反言一致性守卫（Batch 15）**：新增 `oa_drift` 引擎（`src/ai/oa_drift.rs`）读取全量 `oa_rounds` 并比对相邻轮次演化，自动高亮（1）审查员隐含/明确认可的特征与权项、（2）新增对比文件（D3/D4）与新增驳回理由、（3）禁止反言与历史口径一致性红线；新增 `GET /api/oa/:case_id/rounds/diff` 路由并在 OA 分析/答复书生成链路自动注入历史一致性约束；`office_action_response.html` 上线「第1轮 → 第2轮 → 驳回/复审」多轮演化时间线与三段式漂移面板及中英双语词条。 / Added `oa_drift` cross-round OA view drift & estoppel consistency guard (`GET /api/oa/:case_id/rounds/diff`), automatic historical constraint injection during response generation, and multi-round evolution timeline & diff panel in `office_action_response.html`.

## [v0.9.55] - 2026-11-18

### 新增 / Added

- **权利要求树可视化编辑器与专利法第26条第4款自检工作台（Batch 12）**：新增 `claim_validator` 引擎，实现多项从属引用多项从属、前序/正文“所述XX”缺少引用基础、自引用/向后引用等确定性语法校验，并结合 `v25` `chunks_fts` 说明书实施例分块与可选 `ai_client_expert` 核对数值范围与功能限定支撑（第26条第4款）；新增 `POST /api/ideas/:id/claims/validate`、`POST /api/idea/:id/claim-tree` 与 `DELETE /api/idea/:id/claim-tree/:claim_id`，并在 `idea.html` 升级权利要求树为可增删改与一键体检的可视化工作台。 / Added `claim_validator` engine (syntax & antecedent basis checks + `chunks_fts` / optional `ai_client_expert` Art. 26.4 embodiment support validation), `POST /api/ideas/:id/claims/validate`, claim node add/edit/delete routes, and interactive claim tree editor UI in `idea.html`.

## [v0.9.54] - 2026-11-18

### 新增 / Added
- **Batch 11 专利法律状态核验与同族引文图谱联动**：
  - 扩展 `src/search/providers/epo_ops.rs` 解析 `LegalStatus`（`Active`/`Pending`/`Expired`/`Rejected`/`Unknown`）、`family_id` 与前后向引文，支持无 EPO 凭据平稳降级为 `Unknown` 与手动标注；
  - 新增 `GET /api/patent/:id/citation-graph` 与 `POST /api/patent/:id/legal-status`，在专利详情页展示引文与同族列表并在 FTO 看板展示有效/失效徽章。

## [v0.9.53] - 2026-11-18

### 新增 / Added

- **全项目工程包一键 `.zip` 归档与 SQLite `VACUUM INTO` 热备份（Batch 10）**：新增 `GET /api/ideas/:id/archive/zip` 按 5 大标准工程目录（`01_Research_and_FTO` / `02_CAD_and_Mechanics` / `03_Control_and_Simulation` / `04_BOM_and_Delivery` / `05_IP_and_Paper`）全内存流打包项目全套成果；新增 `Database::vacuum_into_backup` / `verify_sqlite_backup` 及 `POST /api/backup/export`、`POST /api/backup/check` 实现零阻塞热备份与完整性校验，前端同步一键导出与一键备份按钮。 / Added 5-folder full project `.zip` archive (`GET /api/ideas/:id/archive/zip`) and SQLite `VACUUM INTO` hot backup & integrity verification (`POST /api/backup/export`, `POST /api/backup/check`).

## [v0.9.52] - 2026-11-18

### 新增 / Added

- **批量 FTO 侵权风险主动扫描与规避设计工作台（Batch 9）**：新增 `fto_scanner` 引擎（`high_red` 全面覆盖 / `warn_yellow` 等同预警 / `safe_green` 缺特征或已失效专利自动标绿，碰撞专利自动生成 3 套含 BOM 成本与性能影响的规避方案）；新增 `POST /api/ideas/:id/fto-scan` 路由与 `idea.html` FTO 红绿灯碰撞看板及一键采纳按钮。 / Added `fto_scanner` batch FTO engine (all-elements & equivalents rules, inactive patent clearance, 3 design-around options), `POST /api/ideas/:id/fto-scan`, and FTO traffic-light dashboard in `idea.html`.

## [v0.9.51] - 2026-11-18

### 新增 / Added

- **多对比文件三维特征矩阵与 OA 修改对照页 Word `.docx` 导出（Batch 8）**：新增 `oa_matrix` 引擎拆解原子特征并定位本案 A33 段落锚点与 D1/D2/D3 公开状态/结合障碍，接入 `POST /api/ai/oa-feature-matrix` 及 OA 页可折叠三维矩阵表；新增 `GET /api/oa/:case_id/export/docx` 生成带红色删除线（`<w:strike/>`）与蓝色下划线（`<w:u w:val="single"/>`）的《权利要求书修改对照页》与三段式《意见陈述书》`.docx`。 / Added `oa_matrix` multi-reference 3D feature comparison engine (`POST /api/ai/oa-feature-matrix`) and `.docx` export with strike/underline revision markup (`GET /api/oa/:case_id/export/docx`).

## [v0.9.50] - 2026-11-18

### 新增 / Added

- **控制系统原型代码生成与闭环响应曲线可视化（Batch 7）**：新增 `control_proto` 模块生成 IEC 61131-3 结构化文本（ST）功能块（含防除零、超限联锁与手自动无扰切换）、多段线性插值标定表与闭环阶跃响应数值仿真（超调量/稳态误差/调节时间）；新增 `POST /api/ideas/:id/control-prototype` 接口及 `idea.html` 基于本地 `Chart.js` 的控制响应曲线可视化与 ST 代码复制面板。 / Added `control_proto` IEC 61131-3 ST generator, piecewise calibration interpolation, closed-loop step simulation, `POST /api/ideas/:id/control-prototype`, and local `Chart.js` curve panel in `idea.html`.

## [v0.9.49] - 2026-11-18

### 新增 / Added

- **离线专利库批量导入提速与工程 BOM Excel 专业导出（Batch 6）**：新增 `batch_import_patents_with_chunks`（单 `BEGIN IMMEDIATE` 事务包裹专利表 + `patents_fts` + 结构化分块 `patent_chunks` + `chunks_fts` 写入与末尾 `optimize` 优化钩子，并接入 `/api/import`）；新增 `GET /api/ideas/:id/delivery-pack/xlsx` 导出三 Sheet 标准 `.xlsx`（工程 BOM 清单 / 电气控制 IO 表 / 样机台架测试验收大纲，含加粗底色表头、冻结首行与自动列宽）及前端「导出 Excel BOM 包」按钮。 / Added transactional `batch_import_patents_with_chunks` with FTS optimize hook and 3-sheet formatted Excel BOM delivery pack export (`GET /api/ideas/:id/delivery-pack/xlsx`).

## [v0.9.48] - 2026-11-18

### 新增 / Added

- **专利附图多模态看图联动与部件标号视觉核对（Batch 5）**：`AiClient` 新增 `chat_with_images`（OpenAI Vision 兼容格式与容灾链），`AppConfig::ai_client_vision` 自动优选商汤 SenseNova / 小米 MiMo / Gemini / Qwen-VL 等视觉通道；新增 `vision_topology` 模块提取附图标号/连接关系/运动干涉与介质未隔离隐患，并与 `part_topology` 说明书文本拓扑交叉核对接入 OA Stage D；新增 `POST /api/ai/vision-figure-check` 接口与 OA 答复页「附图标号与结构核对」按钮（含无视觉模型时的确定性降级）。 / Added multimodal `AiClient::chat_with_images`, `vision_topology` figure-vs-spec designator cross-check wired into OA Stage D, `POST /api/ai/vision-figure-check`, and OA UI button with graceful degradation.

## [v0.9.47] - 2026-11-18

### 修复 / Fixed

- **设置页未配置 Key 模型下拉回退预设与 OA 轮次栏修复**：修复 `settings.html` 在服务商未填 API Key（`status: "not_configured"`）或探测失败时下拉显示「无可用模型」而非回退展示 `AI_PROVIDERS` 预设推荐列表的问题，并修复切回 `custom` 时残留上一服务商 Base URL/Key 链接的问题；修复 `office_action_response.html` 顶部历史轮次栏白底浅字及未选轮次时显示 `"第 {n} 轮"` 占位符的问题。 / Fixed `settings.html` model dropdown falling back to `AI_PROVIDERS` presets when `not_configured`/probe fails and resetting URLs on `custom`; fixed `office_action_response.html` round selector bar dark-theme styling and uninterpolated `{n}` label.

### 新增 / Added

- **证据可核验分析内核 v2（垂直切片）**（设计文档 `docs/design/evidence-kernel-v2.md`）：新增 `src/evidence_kernel/` 模块——claim/evidence 数据模型（claim、source_id、locator、quote、support/contradict/insufficient）、锚点解析器（四套遗留引用格式统一为 (doc_id, kind, number) 三元组）、确定性引用核验器（零 AI：三元组精确匹配 + 引文归一化逐字/滑窗近似匹配，失败即 FAIL，全链禁止数字子串包含判据，落实 [issue 79](../issues/79)）、五维评分（grounding/coverage/legal_reasoning/clarity/consistency，grounding 为乘法门）与自我批判降级循环（未支撑事实句标注【未证实】保留原文）。接入 idea pipeline Finalize 步：核验报告逐句带 E# 证据号追加到分析尾部、`kernel_report` 随快照持久化（不加表）、grounding < 0.5 或证据不足时抑制申请/放弃/转向决策。空检索硬门（InsufficientEvidence）落地：executive 报告不再把无评分折算成 0 分输出"低新颖性"，改为如实输出"证据不足"。
  *Evidence-verifiable analysis kernel v2 (vertical slice): new `src/evidence_kernel/` module with a claim/evidence data model, an anchor parser unifying four legacy citation formats into (doc_id, kind, number) triples, a deterministic citation verifier (zero AI; exact triple match plus normalised verbatim / sliding-window approximate quote matching, no digit-substring passes — [issue 79](../issues/79)), a five-dimension rubric where grounding multiplicatively gates the overall score, and a self-critique downgrade loop marking unsupported factual sentences as 【未证实】 in place. Wired into the idea pipeline Finalize step: per-claim E# verification report appended to the analysis, kernel report persisted in the snapshot (no schema change), and decision recommendations suppressed when grounding < 0.5 or evidence is insufficient. The empty-search hard gate lands end to end: executive reports no longer fold a missing score into 0 with a "low novelty" verdict but state insufficient evidence.*
- **内核扩展：AI 修复轮与结构化报告 API**：`evidence_kernel::ai_repair` 补全 critique-repair 的修复半环——异步修复入口 `run_kernel_with_repair_async`（修复 prompt 只给语料锚点白名单、禁编造编号；修复失败/返回过短自动回退原文），修复轮耗尽后**终局降级兜底**（未支撑句绝不悬空，一律标注【未证实】）；新增 `GET /api/idea/:id/kernel-report` 四态端点（ok / no_snapshot / no_kernel_report / error），结构化返回逐句核验明细、计量与五维评分。
  *Kernel extensions: the AI repair round completes the critique-repair loop — an async entry `run_kernel_with_repair_async` whose repair prompt only offers corpus-derived anchors (fabricated ids impossible), with automatic fallback to the original text on failure, and a mandatory terminal downgrade pass so unsupported sentences never dangle; plus `GET /api/idea/:id/kernel-report`, a four-state endpoint returning the structured per-claim verification detail, metrics and rubric.*
- **答复书修改稿逐字核验门（UA3 v2，M2 第 2 步）**：把「修改后的权利要求」拆成特征句，归一化（豁免指代词/连接语与语序/附图标记与括号/标点/数值范围与单位全半角五类合法撰写变换）后回「原始申请文本（权利要求书 + 具体实施方式段落三元组）」做逐字/滑窗匹配，判据复用 `evidence_kernel` 的核验器与 critic 严格 `Support`。挂接 `check_oa_analysis` 槽位④ 与答复书生成流结束处：零命中特征句**保留原文就地标【未证实】**、`明确记载`类断言整句降级、正文首部阻断横幅、`meta.amendment_unsupported=N` 与 `submission_ready=false`，分析流记致命档（65 分）。旧 17 词表判据 `check_a33_risk` 及其单测整体删除，不留 `#[allow(dead_code)]`。漏放面（同义替换/上位概括/跨实施例拼凑）登记在 `docs/design/evidence-kernel-v2.md` §5.1。
  *Amendment verbatim gate (UA3 v2): amended claims are split into feature sentences, normalised for five classes of legitimate drafting variation, and matched verbatim / by sliding window against the original application text (claims plus embodiment paragraphs); the judge reuses the evidence kernel verifier and the critic's strict `Support` relation. Wired into fact-check slot ④ and the response-letter stream tail: zero-hit features keep their original wording with an in-place 【未证实】 mark, "explicitly disclosed" assertions are downgraded, a blocking banner heads the letter, and `meta.amendment_unsupported=N` / `submission_ready=false` are emitted. The legacy 17-term word-list check and its tests are removed rather than parked behind `#[allow(dead_code)]`; known blind spots are registered in the design doc §5.1.*

---
## [v0.9.19] - 2026-10-23

### 修复 / Fixed

- **上传判型以内容魔数为准**（[issue 97](../issues/97)，PR [#104](../pull/104)）：`/api/upload/compare` 与 `/api/upload/extract` 两个入口新增 `detect_type_by_magic`（`%PDF-` / `PK\x03\x04`），文件名不可信时内容魔数优先、扩展名兜底；失败文案改指真实原因，不再把 PDF 当文本解后误报"文件编码不支持"。经五种 `Content-Disposition` 写法（裸 UTF-8 名 / 仅 `filename*=` / 不解码的百分号串 / 名+`filename*` / 完全无 `filename`）逐一坐实。
  *Upload type detection is now driven by content magic bytes rather than the file name, covering all five `Content-Disposition` forms; a PDF is no longer parsed as text when the name is untrusted, and the error points at the real cause instead of a spurious "encoding not supported".*
- **模型探测不再假绿 / 首启 providers 不再为空**（[issue 98](../issues/98) 与 [issue 107](../issues/107)，PR [#104](../pull/104)）：`/api/ai/models` 先探用户配置的 `AI_BASE_URL` provider，探测失败返回结构化原因（401/403→认证失败，其它→`HTTP <code>`），顶层 `status` 必须由真拿到 ≥1 模型推导；并把该修复遗留的两条互相甩锅的去重条件合并为单一归一化判据，配置 URL 命中已知 provider 时合并为一条 `configured:true`，`providers` 永不为空。
  *The models endpoint probes the configured provider first, returns a structured reason on failure, and derives the top-level status only from a real model; the two dedup conditions that jointly dropped the Ollama entry into an empty array are replaced by one normalised rule so `providers` is never empty.*
- **未知 `oa_type` 显式兜底**（[issue 99](../issues/99)，PR [#104](../pull/104)）：`VALID_OA_TYPES` 成为单一事实源，期限表遍历该常量生成并返回 `valid_types`；未知类型不再静默按最长的 4 个月兜底，改取最保守的最短合法期限 2 个月，并在 `DeadlineResult` 增加 `recognized` / `warning`。
  *Unknown OA types no longer fall back to the longest window; a single source of truth generates the deadline table and returns `valid_types`, the unknown case takes the most conservative shortest window and is flagged via `recognized` / `warning`.*
- **质量分结构化解析**（[issue 100](../issues/100) 与 [issue 106](../issues/106)，PR [#104](../pull/104)）：`/api/ai/oa-quality-score` 经 `parse_quality_score` 输出 `{parsed, score, max, dimensions[], grade, weaknesses, suggestions, raw, out_of_bounds, warning, error}`，解析失败 `parsed:false` 且不产出任何伪数值、越界标记 `out_of_bounds`；前端两处消费块同步改读该结构化契约，`parsed:false` 走 `oa.quality.parseFailed` 双语失败文案并展示 `error`/`raw`，成功态渲染总分/max/六维/等级，不再有 `undefined`/`NaN`/`0/10`。
  *Quality scores are parsed into a structured contract with no fabricated number on failure and out-of-range marking; both front-end consumers were migrated to the new shape, the parse-failure path renders bilingual failure text, and the success path no longer shows undefined/NaN/0-of-10.*
- **失败文案不再是死代码**（[issue 111](../issues/111)，PR [#104](../pull/104)）：`parsed:false` 渲染块前的 `if (data.error && data.parsed !== true){alert;return}` 把任何失败响应都截走，使双语失败文案永不可达；现将该 guard 移到渲染块之后（改为 `else if (data.error)`），并补上块 1 缺失的 `div.innerHTML = html;`，失败 UI 可达。
  *A guard placed ahead of the `parsed:false` render block swallowed every failure response and made the bilingual failure text dead code; it is relocated after the block (as `else if (data.error)`) and the missing `innerHTML` assignment is restored, so the failure UI actually renders.*

### 测试基建 / Test infrastructure

- **测试桩进程内独占端口，去 python3 依赖**（[issue 105](../issues/105)，PR [#104](../pull/104)）：集成测试桩改为进程内 `TcpListener::bind("127.0.0.1:0")` 独占端口 + 就绪探测，去掉 `Command::new("python3")` 与 `open(...,'r')` 不指定编码的假设，Windows 本机不再因缺 `python3`/cp936 必红，Linux CI 同样成立。被测 app 侧 `free_port()` 的 TOCTOU 残留另记 [issue 110](../issues/110)（仍 OPEN）。
  *Integration stubs now bind an exclusive in-process port with a readiness probe, removing the `python3` dependency and encoding assumptions; a residual app-side `free_port()` TOCTOU is tracked separately and remains open.*
- **评分契约双向负控 + 真实 DOM 断言**（PR [#104](../pull/104)）：`issue_106_score_contract` 从模板源码反推消费键并要求后端齐备（后端改名必被 neg-A 抓、模板多读必被 neg-B 抓）；`dom_render_106.mjs`/`.rs` 用真实 `parsed:false`+非空 `error` 响应断言渲染 HTML 含双语失败文案且 `alert` 不触发（同时承重 [issue 111](../issues/111)），三条独立负控红集互不相同。

### 验证 / Verification

- 每个修复均含**双向负控**（植入必红、合法写法不误红），原始输出与退出码记录在 PR [#104](../pull/104) 正文与各 issue 关闭评论；复盘条目见 `docs/errors.md` ㉒–㉙。
- 合并前由指挥方本机（Windows）独立复现：`cargo fmt --all --check` rc=0、`cargo clippy --all-targets -- -D warnings` rc=0；真实 Linux CI 12 项检查全绿。
- `Cargo.lock` 中 `innoforge` 版本与 `Cargo.toml` 同步至 `0.9.19`（发版顺带，避免任何源码构建脏工作树）。

---
## [v0.9.18] - 2026-10-21

### 修复 / Fixed

- **零证据不再宣称高新颖性**（[issue 70](../issues/70)，PR [#81](../pull/81)）：检索无结果时 `novelty_score` 不再顶格 100，改判 `InsufficientEvidence` 并在报告里给出可执行的下一步。`diversity_score` 无数据时不再伪造 8.0。
  *No-results searches no longer report novelty 100; the pipeline now yields `InsufficientEvidence` with actionable next steps, and `diversity_score` is no longer fabricated from empty data.*
- **中文短串被误判为人名 / 多词整句 LIKE 零命中**（[issue 72](../issues/72)，PR [#84](../pull/84)）：按字符数（非字节）判定查询形态，取消"姓氏表"路由门——姓名识别降级为提示而非过滤器；多词查询改为分词 OR LIKE，响应新增 `matched_fields` / `applied_filter` / `reason`。
  *Two-character Chinese technical terms are no longer routed as personal names (the surname gate was removed in favour of a hint), and multi-word queries are tokenised into OR LIKE clauses instead of matching literally as one phrase.*
- **多词 OR 检索按命中 token 数排序**（[issue 85](../issues/85)，PR [#95](../pull/95)）：`ORDER BY (Σ CASE WHEN 命中 THEN 1 ELSE 0 END) DESC, filing_date DESC`，命中计数与 `WHERE` 的 OR LIKE 共用同一 `const FIELDS`（单一事实源），排序发生在 `LIMIT/OFFSET` 之前 ⇒ 全局序。文档此前承诺"按相关性排序"而 SQL 实为按申请日倒序，现已一致。
  *Multi-token results are now ordered by hit count (with `filing_date DESC` only as a tie-breaker); the sort expression and the WHERE clause share one column set, and ordering happens before pagination. `relevance_score` is documented as a display score distinct from the sort key.*
- **多字节 Key 导致接口断连与沙箱 panic**（[issue 73](../issues/73)，PR [#87](../pull/87)）：`mask_api_key` 改按字符切片；非 ASCII Key 在入口即 400 拒绝且不落库；沙箱统一使用 `safe_truncate`；新增 `tests/no_unsafe_byte_slice.rs` 基线守卫。
  *API-key masking now slices by character rather than byte; non-ASCII keys are rejected with 400 before storage; the sandbox uses a single safe truncation helper, backed by a new byte-slice baseline guard.*
- **首启假绿灯：占位 key 被当成"已配置"**（[issue 68](../issues/68)，PR [#91](../pull/91)）：新增单一判据 `routes::is_placeholder_api_key` / `is_ollama_url`，`ai_api_key_configured` 仅在真正配置时为真；首页状态与 `/api/ai/models` 探测同源，不再各算一套。
  *Placeholder keys (including the default `"ollama"`) no longer count as configured; the dashboard derives AI status from the same provider probe as the models page.*
- **设置页四处"永不终结 / 张冠李戴"的界面状态**（[issue 69](../issues/69)，PR [#94](../pull/94)）：① 状态栏不再硬编码服务商名，改取当前 provider 显示名；② `custom` provider 的两个模型下拉在 `return` 前落到明确终态，并统一 `DOMPurify.sanitize` 口径；③ 占位 Key 回显空串而非 `****`；④ FreeCAD 探测加 10s / 启动 30s 超时上限，超时与失败各有终态文案与重试入口，四层嵌套 WARN 压成一行。
  *The settings page no longer shows four misleading states: provider label is derived from the selected provider, custom-provider dropdowns reach a terminal state, placeholder keys render as an empty box, and the FreeCAD probe has bounded timeouts with explicit failure/timeout text plus a retry entry.*
- **隐私守卫形状网位数与覆盖域**（[issue 71](../issues/71)，PR [#92](../pull/92)）：申请号正则改为 `(?:\d{12}\.\d|\d{13})`、公开号改为 `CN\d{9}[A-Z]{1,2}`（保留历史形态），扫描域从 `src/` 扩到 `docs/` + `tests/` + `templates/`；新增合成段 allowlist 与常驻双向阳性对照；同 PR 清掉此前烤进源码的第三方真实公开号、发明人姓名与机构名。
  *The case-data shape net now matches current CNIPA formats and covers docs/tests/templates as well as source, with an explicit synthetic allowlist, permanent two-way positive controls, and third-party real identifiers removed from the repository.*

### 文档 / Documentation

- **API 覆盖推进到 115/145**（[issue 62](../issues/62)，PR [#86](../pull/86) / [#89](../pull/89) / [#93](../pull/93)）：R23/R24 累计补齐创意、OA、配置、聊天记录、收藏夹、标签、IPC 等端点说明与 3 条页面路由，覆盖统计口径统一为 method+path 并集去重；`api_doc_guard` 修正"路径里的动词被当成 HTTP 方法"与"多方法路由只记第一个"两处解析缺陷。
  *Documented endpoint coverage advanced to 115/145 (~79%) with a normalised method+path counting rule, and the doc guard's route parser fixed for method-words inside paths and multi-method routes.*

### 验证 / Verification

- 每个修复均含**双向负控**（植入必红、合法写法不误红），原始输出与退出码记录在对应 PR 正文；复盘条目见 `docs/errors.md` ⑰–㉑。
- 合并前由指挥方本机独立复现：`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、各 issue 专项测试；合入后 CI 12 项检查全绿。
- Release 资产由 `.github/workflows/release.yml` 在 tag push 时构建四平台包，并断言资产名逐字齐全后才发布。

---
## [v0.9.17] - 2026-10-17

### 修复 / Fixed
- **innoforge-mcp 四处缺陷修复**（[issue 61](../issues/61)）：`patent_compare` 端点路径修正、`BASE_URL` 改为环境变量级联、启动信息输出、所有声明工具的 dispatch 接线。新增 `tests/mcp_server_guard.rs` 守卫测试
- **OAuth callback URL 端口统一**（[issue 33](../issues/33)）：`oauth_callback_url()` 接受 `listen_port` 参数，`AppState` 新增 `listen_port` 字段，启动自检打印实际回调地址
- **迁移原子性测试调用生产路径**（[issue 13](../issues/13)）：`run_migration_tx` 提为 `pub fn`，测试直接调用生产函数而非手动创建事务，具备真正的检测能力。新增幂等验收用例

### 新增 / Added
- **测试隔离**（[issue 60](../issues/60)）：`tests/issue_17_synthetic_fixtures.rs` 中每个测试使用独立 `INNOFORGE_HOME` 临时目录，新增 `two_test_cases_resolve_different_db_path` 验证两个测试实例解析不同数据库路径

### 验证 / Verification
- `cargo fmt --check` ✅ / `cargo test` ✅
- 迁移原子性自检：非原子 `run_migration_tx` → 1 test FAILED；恢复原子 → 11 tests pass

---
## [v0.9.16] - 2026-10-16

### 修复 / Fixed
- **#21: OA 页内联 JS 语法错误导致整页交互失效**（`bfd547f`）：`office_action_response.html` 与 `compare.html` 中非 async 函数内使用 `await`，经典脚本解析器将 `await` 视为标识符并抛出 `Unexpected identifier`，整页 JS 停止执行。新增 `tests/inline_scripts_parse.rs` 守卫：所有模板内联 `<script>` 经 `node --check` 解析，且静态扫描非 async 函数体内的 `await`
- **#15: 原生 `prompt()/confirm()` 换成页内弹窗**（`b53ba0b`）：消除浏览器原生对话框，改为页内 modal 交互，避免阻塞 UI 线程并统一视觉风格。新增 `tests/no_native_dialog.rs` 守卫禁止 `prompt(`/`confirm(` 出现在模板中
- **#16: 8 处硬编码英文提示进 i18n**（`e9ec0ad`）：将 8 处直接写在 HTML 中的英文提示文本改为 `t()` 国际化调用，由 `static/i18n.js` 统一管理。新增 `tests/no_english_dialog_literals.rs` 守卫扫描模板中的硬编码英文对话框文本
- **#14: 数据库路径改为平台数据目录**（`9bc0afc`）：数据库路径改为 `~/.local/share/innoforge/` 而非当前工作目录。新增 `tests/db_path_resolution.rs` 验证路径解析逻辑
- **#19: 启动时校验 SQLite 文件头**（`533dec4`）：损坏的数据库文件被隔离重命名而非毒化平台目录
- **#13: 迁移进事务并可自愈**（`533dec4`）：每条迁移在 `run_migration_tx` 中以 `unchecked_transaction` 包裹，DDL 与版本号更新原子提交；进程被杀中途迁移会整体回滚，下次启动从上一完整版本继续

### 新增 / Added
- **#7: 逐按钮回归进入 CI**（`40fb98d`）：E2E 测试新增逐按钮 sweep，对每个页面的每个 `<button>` 执行点击并捕获 console error / dialog / 出网请求 / 5xx 响应，断言数由 e2e_test.mjs 的 expectedPasses 统一定义
- **#17: 合成 fixture 与假 AI provider 桩**（`0312d24` `c246f6d`）：`tests/fixtures/synthetic_patent.json` 提供不含任何真实案件标识的合成数据；`tests/helpers/fake_ai_stub.rs` 在 `TcpListener::bind("127.0.0.1:0")` 上为每个测试独立占端口，返回受控固定响应
- **#22: CI 拆分为七个独立 job 零 needs**（`d055f4f`）：原 `test` job 拆为 `fmt` / `clippy` / `test` / `privacy-guards` / `template-guards`，`e2e` 不再 `needs: [test, lint]`，任一 job 失败不连坐其他。分支保护必需检查同步更新

### 验证 / Verification
- `cargo fmt --check` ✅ / `cargo clippy --all-targets -D warnings` ✅ / `cargo test` ✅
- 隐私长句守卫（494 条摘要）离线复扫 ✅
- CI 七项全绿：`fmt` / `clippy` / `test` / `privacy-guards` / `template-guards` / `lint` / `e2e`

---
## [v0.9.15] - 2026-10-14

### 验证 / Verification
- **E2E 补 11 条运行时断言（`expectedPasses` 60 → 71）**：8 个页面各自断言所有 http(s) 请求与本服务同一 authority（对外域名零请求），`/search` 另断言 `window.Chart` 是 function、有版本号，并就地构造实例、确认画布出现非透明像素
- 本版不含产品代码改动，仅把 #6 的 Chart.js 本地化从"静态证据"升级为"运行时回归"，防止 CDN 外链回归时 CI 仍然全绿
- `cargo fmt --check` ✅ / 隐私长句守卫（494 条摘要）离线复扫 ✅ / CI 六项 ✅

---
## [v0.9.14] - 2026-10-13

### 新增 / Added
- **POST /api/ai/prohibition-check**：禁令自检端点，并接入 audit-checks
- **Chart.js v4.5.1 本地化**：`static/vendor/chart.umd.min.js`（208,522 B）与 MIT 许可证文件入树，`templates/search.html` 改本地引用，去掉 jsDelivr 外链
- **no_cdn_scripts 守卫**：`templates/**` 与 `static/**` 的 HTML 中出现任何 http(s) 外链 `<script src>` 即 fail，白名单为空

### 修复 / Fixed
- **换案数据隔离**：新增「清空本案输入」，新一轮不再继承上一案数据；同步重置答复期限（此前会残留上一案的届满日）
- **`{n}` 占位符插值**：初始对比文献行 placeholder、`oa.workflow.round`、`oa.diff.from/to` 全部改为带变量渲染，页面上不再出现字面量 `{n}`
- **`cargo fmt --check` 转绿**：`tests/no_cdn_scripts.rs:77` 的多行链折为单行

### 验证 / Verification
- CI 六项全绿：`test` / `lint` / `compare` / `compute (ubuntu)` / `compute (windows)` / `e2e`。此前 `e88fc23` 因格式步先失败，同一 job 的隐私守卫与整段 e2e 被连坐跳过，这次是它们第一次真正跑过
- **no_cdn_scripts 负向验证成立**：临时分支 + PR #10 注入一行 jsDelivr 外链 ⇒ 守卫 FAIL 并点名文件与 URL（exit 101），同 job 内两条隐私守卫仍 ok；PR 已关闭未合并、分支已删
- **Chart.js 运行时实测**：本地构建起服务后 `typeof window.Chart === "function"`、版本 4.5.1、页面全部 `script[src]` 均为本地路径、加载过程零外部域名请求
- 隐私内容级复扫：整树 339 文件 / 494 条 12 字摘要，长句与案件号命中均为 0

---
## [v0.9.13] - 2026-10-13

### 修复 / Fixed
- **12 个审计模块接线**：POST /api/ai/audit-checks 端点接入全部审计模块
- **8 处 Regex 静默失败改为显式 panic**：`.ok()` → `.expect()`，正则编译失败不再被吞
- **修恒真断言与中文引号不匹配的引文正则**
- **模板哈希 compare 恒红修复**：Out-File UTF-16LE BOM 导致比较永远失败，修复编码并加负向验证
- **release 工作流改为仅由 tag 触发**

### 新增 / Added
- **494 条 sha256 摘要的长句守卫**：tests/no_case_data_in_repo.rs 内嵌 494 条案件长句的 sha256 摘要，按 12 字滑窗扫描 git ls-files 全树，命中即 panic
- **guard-tag 工作流**：push tags v* 与 workflow_dispatch 触发，overlay main 守卫文件后扫描目标 ref，不构建不上传
- **release validate 卡守卫**：release.yml 的 validate job 在构建前跑守卫测试，命中即阻止发版
- **Cargo.lock 入库**
- **.gitattributes 声明 eol=lf**

### 验证 / Verification
- cargo fmt ✅ / cargo clippy --all-targets -D warnings ✅ / cargo test ✅

---
## [v0.9.11] - 2026-10-04

### 新增 / Added
- **多轮对抗推演（博弈推演）**：新增 POST /api/ai/oa-adversarial 端点。审查员与代理师多轮博弈交锋，输出经压力测试的终稿答复书
  - 审查员角色：精通三步法/组合对比/公知常识判断，逐轮升级攻击深度（基础质疑→组合攻击→法理深攻→穷尽攻击），预判代理师辩法并提前封堵
  - 代理师角色：精通技术效果法/技术偏见法/举证责任转移，逐轮升级防御深度（基础论证→多角度布防→体系论证→穷尽防御），预判审查员攻击方向并提前加固
  - **目标驱动停止**：审查员评估 ≥ 85% 且无 high 质疑则达标停止，未达标诚实报告差距（不自欺欺人）
  - 硬安全上限：最多 7 轮，1 轮够就 1 轮
  - 输出：transcript + final_response + confidence_score + weak_points + goal_achieved + goal_threshold
  - 前端 OA 答复页新增「🔄 多轮对抗推演」按钮与结果面板
  - i18n 双语支持（oa.adversarial.* 共 34 keys）
- **Multi-round adversarial deliberation**: POST /api/ai/oa-adversarial. Examiner vs agent multi-round debate with goal-driven stopping (threshold 85%, max 7 rounds). Escalating attack/defense depth per round. Honest gap reporting when goal not met.

---

## [v0.9.10] - 2026-10-04

### 修复 / Fixed
- **关键修复：OA 轮次路由冲突导致服务器启动 panic** — GET /api/oa/rounds/:patent_id 与 PUT /api/oa/rounds/:id 路径模式冲突，axum 拒绝注册。PUT 路由改为 /api/oa/rounds/update/:id，前端同步修改。**这是 v0.9.5 无法启动的根因之一**
- **Critical fix: OA rounds route conflict causing server panic on startup** — axum rejected duplicate path pattern. PUT route changed to /api/oa/rounds/update/:id.

### 新增 / Added
- **第四阶段全流程追踪与自动化**：P4-T1 证据自动收集 + P4-T2 多轮答复全流程追踪 + P4-T3 最终验证，全部完成
- **P4-T1 证据自动收集与整理**：新增 POST /api/ai/oa-collect-evidence 端点，从专利全文、对比文献、OA 文本中自动提取证据段落，按 5 种类型分类（说明书支持/区别点/技术效果/现有技术缺陷/实验数据），每条证据标注来源、相关性评分。前端 OA 答复页新增"📁 证据中心"区域
- **P4-T2 多轮答复全流程追踪**：新增 oa_rounds 数据库表（迁移 v24），记录每轮 OA 的发文、答复、审查结果。新增 4 个 API 端点。前端专利详情页新增 OA 时间线标签页
- **P4-T3 最终验证**：全量验证通过

### 验证 / Verification
- cargo fmt ✅ / cargo clippy -D warnings ✅ / cargo test 508 passed ✅
- HTML 函数完整性扫描 ✅ 8 模板全通过
- **真实启动测试 ✅** 服务器正常启动，核心 API 响应正常
- **OA 答复生成测试 ✅** 输入真实 OA 文本，AI 成功生成 3132 字专业答复书
- **AI 聊天测试 ✅** 对话正常响应

---

## [v0.9.9] - 2026-10-03

### 新增 / Added
- **第三阶段智能决策支持**：P3-T1 答复策略智能推荐 + P3-T2 权利要求修改模拟器 + P3-T3 答复质量量化评估，全部完成并通过验证
- **P3-T1 答复策略智能推荐**：新增 `POST /api/ai/oa-strategy-recommend` 端点，根据 OA 类型、对比文献特征、专利技术领域自动推荐最优答复策略（修改权项/增加从属权/争辩创造性/组合策略），每个策略有成功概率估计和优先级排序。前端 OA 答复页新增"💡 智能推荐策略"按钮
- **P3-T2 权利要求修改模拟器**：新增 `POST /api/ai/oa-claim-simulate` 端点，用户输入修改后的权利要求，AI 模拟审查员逐项检查（说明书支持、新颖性、创造性、保护范围），输出总体判断和修改建议。前端左右分栏编辑，检查结果用 ✅/❌/⚠️ 颜色标注
- **P3-T3 答复质量量化评估**：新增 `POST /api/ai/oa-quality-score` 端点，对生成的答复文本进行 6 维度量化评分（逻辑严密性、证据引用充分性、区别技术特征论证、修改合理性、措辞专业度、回复完整性），输出加权总分、A/B/C/D 等级、薄弱点分析、改进建议。前端展示 SVG 雷达图 + 评分进度条 + 总分等级卡片

### 验证 / Verification
- cargo fmt ✅ / cargo clippy -D warnings ✅ / cargo test 37 passed ✅
- HTML 函数完整性扫描 ✅ / ESLint 0 errors ✅

---

## [v0.9.7] - 2026-10-03

### 新增 / Added
- **答复质量量化评估**：新增 `POST /api/ai/oa-quality-score` 端点，对生成的答复文本进行 6 维度量化评分（逻辑严密性、证据引用充分性、区别技术特征论证、修改合理性、措辞专业度、回复完整性），输出加权总分、A/B/C/D 等级、薄弱点分析、改进建议。前端 OA 答复页新增"📊 质量评估"按钮，点击后展示 SVG 雷达图 + 评分进度条 + 总分等级卡片
- **Response quality scoring**: New `POST /api/ai/oa-quality-score` endpoint with 6-dimension quantitative scoring (logic, evidence, distinction, modification, tone, completeness), weighted total, letter grade, weakness analysis, and improvement suggestions. Frontend shows SVG radar chart + score bars + grade card
- **权利要求修改模拟器**：新增 `POST /api/ai/oa-claim-simulate` 端点，用户输入修改后的权利要求，AI 模拟审查员逐项检查（说明书支持、新颖性、创造性、保护范围），输出总体判断和修改建议。前端 OA 答复页新增"🔧 权利要求修改模拟器"按钮，左右分栏编辑（原始 vs 修改后），检查结果用 ✅/❌/⚠️ 颜色标注
- **Claim modification simulator**: New `POST /api/ai/oa-claim-simulate` endpoint that simulates examiner review of modified claims (support, novelty, inventiveness, scope). Frontend shows side-by-side editor with pass/fail color-coded results

---

## [v0.9.6] - 2026-10-03

### 新增 / Added
- **一审-二审对比分析**：新增 `GET /api/oa/history/:patent_number/diff` 端点，自动关联同专利号历史 OA 记录，生成相邻轮次差异对比（OA 类型变化、分析深度变化、驳回理由新增/消失、对比文件增减、权利要求变化）。二审驳回分析时自动将一审历史上下文注入 AI prompt，为 AI 提供历史决策上下文。前端 OA 答复页二审驳回时自动调用 diff API 并展示差异对比 UI（新增驳回理由标红、已克服问题标绿）
- **First-second examination diff analysis**: New `GET /api/oa/history/:patent_number/diff` endpoint that auto-correlates historical OA records by patent number, generating adjacent-round diffs. First-exam history context is auto-injected into AI prompt for second-rejection analysis.

---

## [v0.9.5] - 2026-10-03

### 修复 / Fixed
- **OA 讨论 AI 回复为空/推理过程泄露**：glm-5.2 等推理模型流式返回时，`content` 为最终回复、`reasoning_content` 为推理过程。旧代码将 `reasoning_content` 当作回复发出，且 `max_tokens` 不足导致 `content` 为空。修复三处：(1) 流式取值加 `filter(!is_empty)` 避免空字符串阻塞回退 (2) 兜底逻辑排除 `reasoning_content`/`role`/`finish_reason` 元数据字段 (3) `max_tokens` 从 16384 增至 32768 适配推理模型
- **OA 讨论 `network error` 崩溃**：`src/ai/fact_check.rs` 第 177 行 `text[..end]` 在 `end` 落在 UTF-8 多字节字符中间时 panic（`byte index is not a char boundary`），导致讨论 API 返回 500。改用 `char_indices().take_while()` 安全计算 char boundary

---

## [v0.9.4] - 2026-10-03

### 修复 / Fixed
- **致命 bug**：`getResponseButtonText()` 无限递归导致 OA 答复页分析功能完全崩溃（`Maximum call stack size exceeded`）。非 `reject_review` 分支递归调用自身，修复为返回默认文本
- i18n key 不匹配：代码用 `oar.btnGenerate` 但 i18n 表定义为 `oar.btnGenerateResponse`，导致按钮显示原始 key 而非翻译文本
- `data-i18n` 属性从 `oar.btnGenerate` 修正为 `oar.btnGenerateResponse`

### 改进 / Changed
- 为 `reexamination_request`（复审请求书）、`reexamination_decision`（复审决定答复）、`admin_lawsuit`（行政诉讼）三种 OA 类型添加专属按钮文本和 Section 5 标题
- 添加对应中英文 i18n key（`btnGenerateReexamReq`/`btnGenerateReexamDecision`/`btnGenerateAdminLawsuit` 等）

---

## [v0.9.3] - 2026-10-02

### 新增 / Added
- 版本号可见化：启动时控制台打印版本号，新增 `/api/version` 端点，所有页面侧边栏底部显示版本号，设置页标题栏显示版本号

### 修复 / Fixed
- `cargo fmt` 格式化修复（tests/ai_smoke_test.rs），解决 CI `cargo fmt --check` 持续失败
- release.yml Gitee 同步改为可选（未配置 `GITEE_TOKEN` 时跳过而非报错）

---

## [v0.9.12] - 2026-10-12

### 新增 / Added
- §6.3 真实 AI 冒烟测试（DeepSeek 主路径，7 个端到端场景）
- §6.1 单元测试加强（OA/parser/upload 覆盖率提升）

### 修复 / Fixed
- §3.3 OCR 异步化 — spawn_blocking 避免阻塞 Tokio 运行时
- **Windows 构建下 `/api/version` 的模板哈希不可用**：`build.rs` 把 `templates\x.html` 这种带反斜杠的路径交给 GNU `sha256sum`，而后者对含反斜杠的文件名会在整行输出前加 `\` 作转义，于是取到的"哈希"是 65 字符脏串（形如 `\70fec…`）。后果是"用模板 sha256 认部署版本"这一用法在 Windows 产物上永远判不一致。现统一以正斜杠传参、并对 token 强制 64 位小写十六进制校验（不合规时打 `cargo:warning` 并记 `unknown`，不再静默接受）。新增测试 `version_template_hashes_are_clean_sha256`；已做反向对照验证——把 `build.rs` 退回旧写法后该测试红（报 `len=65`），修复后绿。
- **禁令 P3 从未触发过**：`src/ai/prohibition_check.rs` 原用 `(?<!并非)(?<!不是)(?<!不属于)公知常识`，而 Rust 的 regex 不支持 look-around，`Regex::new(...)` 恒返回 Err → 规则恒不触发。既有测试只断言"不应触发"，恒不触发也能空过，因此缺陷长期不可见。改为等价的字符扫描（`match_indices` + 否定前缀判定），并补 `bare_gongzhichangshi_triggers_p3`（正向必须触发）与 `all_negation_prefixes_suppress_p3`（三个否定词各自豁免）。
- **CI 门禁清零，且未降低强度**：`cargo fmt --check` 在原树有 61 处漂移；`cargo clippy -- -D warnings` 有 89 处 `dead_code`，根因是 `src/main.rs` 与 `src/lib.rs` 各自声明整棵 `mod` 树、同一份代码编译两次。后者按模块在 `src/ai/mod.rs` 逐条 `#[allow(dead_code)]` 并注明原因，使"尚未接线"仍是代码里可读可数的清单，而不是被静音消失。
- **干净检出跑不动测试**：隐私守卫 `tests/no_case_data_in_repo.rs` 在没有 `.git` 的源码包上直接 panic（`git ls-files failed`），现回退为整树遍历并显式打印扫描方式与文件数（拒绝"拿不到清单就当满分"）；`tests/test_presubmit_r7.rs` 写入未创建的 `data/uploads/` 导致崩溃，现先 `create_dir_all`。实测全量：1393 passed / 0 failed / 42 ignored。

### 文档 / Docs
- 发布面对齐现实（多处"照说明走会失败"）：可执行名统一为 `innoforge-server`；删除不存在的 `start.sh`、未随包提供的 `start.bat` 说法、无构建产物的 Android APK、从未发布的 Docker Hub 镜像；`Dockerfile` 补齐编译期必需的 `build.rs` 与 `templates/static`（原写法编译不过）并改正 bin 名；AI 服务商清单按 `templates/settings.html` 实际内置的 9 个预设重写（删除代码中不存在的 NVIDIA/Ollama 与无法核实的收费断言）；监听地址如实写为 `0.0.0.0:3000` 且无鉴权，并提示勿裸暴露公网；流水线步数按 `PipelineStep::TOTAL_STEPS` 改为 16 步；移除 gitee 镜像入口与三个尚不存在的关联仓库链接；新增「已知限制」（图表依赖 jsDelivr CDN，离线不渲染）。

---

## [v0.9.2] - 2026-10-02

### 修复 / Fixed
- **OA 页面多个功能失效**：v0.9.1 的 DOMPurify.setConfig 修复仅应用于 office_action_response.html，其他页面（compare/ai/idea/patent_detail/search/settings）的 DOMPurify.sanitize() 仍默认剥离 onclick 事件处理器，导致这些页面中动态生成的按钮（复制、导出、讨论、生成答复书等）点击无反应。现已统一为所有使用 DOMPurify 的模板添加 setConfig({ADD_ATTR: ['onclick', 'onkeydown', ...]}) 全局配置
- 影响范围：分析结果区域的 15 个动态按钮（复制结果、导出 Markdown、开始讨论、修改权利要求、导出答复草稿、生成答复书、导出讨论记录、发送讨论、新讨论、导入讨论、加载历史分析等）此前全部失效，现已修复

---

## [v0.9.1] - 2026-10-02

### 修复 / Fixed
- **OA 类型标签不随选择变化**：选择「驳回后复审」时按钮文字和章节标题现在正确显示为「生成复审请求书」和「复审请求书草稿」，不再固定显示「生成意见陈述书」
- **AI 讨论发送无反应**：DOMPurify.sanitize() 默认剥离 onclick/onkeydown 事件处理器属性，导致动态生成的讨论面板发送按钮点击无反应。添加 DOMPurify.setConfig({ADD_ATTR: [...]}]) 全局配置允许内联事件处理器

---

## [v0.9.0] - 2026-10-01

### 新增 / Added
- 检索↔创意验证全链路贯通（MC1）：SourceChain 多源检索 + RAG 全文切片聚类 + 结构化引用编号
- OA 链路事实核查全覆盖（MC2）：答复书生成前预检 + 讨论回复后追检
- innerHTML XSS 防护加固（MC3）：72 处 innerHTML 赋值补加 DOMPurify.sanitize()

---

## [v0.8.0] - 2026-09-22

### 新增 / Added
- **检索↔创意验证全链路贯通**（M-C / MC1）— pipeline 检索步骤改用 SourceChain 多源链（SerpAPI + GooglePatentsXhr + EpoOps），PriorArtCluster 聚类集成 RAG 全文切片，创意报告引用对齐 MB3 的 {ref_no, patent_id} 结构化形状。
  Search↔idea-validation pipeline integration: pipeline search now uses SourceChain multi-source chain, PriorArtCluster clusters incorporate RAG full-text chunks, and idea report citations align with MB3's structured {ref_no, patent_id} shape.
- **OA 链路事实核查全覆盖**（M-C / MC2）— OA 答复书生成前做事实核查（致命档拒绝生成），OA 讨论回复后追加事实核查报告，与 OA 分析共用 check_oa_analysis 函数。
  OA fact-check full coverage: response-letter generation pre-checks facts (fatal-level rejects generation), discussion replies append fact-check reports, all sharing the same check_oa_analysis function.
- **innerHTML XSS 防护加固**（M-C / MC3）— 全模板 72 处未保护的 innerHTML 赋值补加 DOMPurify.sanitize() 包裹，i18n.js 全局 DOMPurify fallback 确保加载失败时仍有保护。
  innerHTML XSS hardening: 72 unprotected innerHTML assignments across templates wrapped with DOMPurify.sanitize(), with i18n.js global DOMPurify fallback ensuring protection even on load failure.
- **深度分析自动抓取全文并引用原文片段**（M-B / MB2+MB3，PR #44+#33）— 深度分析现在会自动为最相关的若干篇专利抓取公开全文（无需付费 API Key），并在报告中引用专利原文片段，每条引用可反查回库内该专利的切片原文。
  Deep analysis now auto-fetches public full text for the top-N most relevant patents (no paid API Key needed) and cites patent original-text fragments in the report, each citation traceable back to the in-DB chunk.
- **创意报告新增决策建议段**（M-B / MB4，PR #34）— 明确给出申请 / 放弃 / 转向，并附不少于 3 条可溯源理由。
  Idea analysis reports now include a decision-recommendation section: file / abandon / redirect with ≥3 traceable rationales.
- **事实性结论强制附来源**（M-B / MB4，PR #34）— 分析报告的事实性结论附来源（专利号 + 段落/权利要求号），无来源的结论标注为推测。
  Factual conclusions in analysis reports must carry a source (patent number + section/claim); unsourced conclusions are marked as speculative.
- **AI 事实核查扩展到创意分析**（M-B / MB1，PR #35）— 编造法条、页码、引用或无来源数据会被标注，达到致命档时中止并给出可读原因。
  AI fact-checking extended from OA replies to idea analysis: fabricated statutes, page numbers, citations, or unsourced data are flagged; fatal-severity issues abort with a human-readable reason.
- **新入库专利自动生成检索向量与文本切片**（M-B / MB0+MB3，PR #38+#33）— 入库时自动生成字符 n-gram 向量与文本切片，无需手动触发。
  Newly imported patents auto-generate character n-gram vectors and text chunks at insert time, no manual trigger needed.
- **检索诊断面板**（M-A / MA5b，PR #20）— `/api/search/online` 响应新增 `attempts` 键，逐源记录尝试状态（成功/失败/跳过）、耗时、命中数与用户可读的错误原因；检索页新增折叠诊断面板展示这些记账（SerpAPI 未配 Key 的静默降级从此可见，降级不再是黑盒）。面板全程 `createElement + textContent` 安全渲染，摘要截断仅用于显示、悬停保留全文。
  Search diagnostics panel: `/api/search/online` now returns an `attempts` key recording per-source status (success/failure/skipped), latency, hit counts and human-readable error reasons, surfaced in a collapsible panel on the search page — the silent "no SERPAPI_KEY" degradation is now visible instead of a black box. Rendered safely via `createElement + textContent`; display truncation never touches the underlying data.
- **检索语言/辖区过滤器**（M-A / MA3，PR #21）— 检索页新增「自动 / 中文 / 英文 / 不限」语言下拉（默认「自动」，不选时请求与旧版逐字一致）；显式选择优先级最高（显式 language > 辖区 > 关键词自动判定），中文关键词默认命中以 CN 专利为主，英文用户可反向覆盖。
  Language/jurisdiction filter: the search page gains an "Auto / Chinese / English / Any" selector (default Auto = byte-identical legacy requests). Explicit choice wins over region and auto-detection, so CN-keyword queries skew to Chinese patents by default while English users can override.
- **「冷却中」徽标与 SerpAPI 配额预警**（M-A / MA6b，PR #25）— 检索响应新增顶层 `cooldowns` 结构化键（源名 + 剩余秒数，无冷却时整键省略、旧响应逐字节不变）；诊断面板据此显示「冷却中 · 剩余 Ns」专属徽标（只认结构化数据、不解析文案），SerpAPI 余额低于月度配额 10%（或 100 次）时给出预警，余额未知或是「未配 Key 的静默降级」时不误报。
  Cooldown badges & SerpAPI quota alert: search responses may carry a top-level structured `cooldowns` key (source + remaining seconds; omitted entirely when nothing is cooling down, keeping legacy responses byte-identical). The diagnostics panel renders a "cooling down · Ns left" badge from it (structured data only, never parsed from text), and warns when the SerpAPI balance drops below 10% of the monthly quota (or 100 calls) — without false alarms for unknown balance or unconfigured-key degradation.
- **导出聊天记录（供其它 AI 核对）** — 研创台讨论区新增「导出对话」按钮：把该创意的全部讨论记录（用户提问与 AI 回复，按时间排序，含标题/描述）导出为干净的 Markdown 文件，可导入其它 AI 做交叉核对；不再依赖「导出结论」，保留的是原始对话而非整理后的摘要。后端新增 `/api/idea/:id/chat/conversation`（GET）返回结构化 JSON，前端 `exportConversation()` 生成 `.md` 下载。同时把「导出结论」生成的讨论定论作为下一轮「继续迭代」的研究种子（讨论→定论→迭代闭环）。
  Conversation export for external-AI validation: the idea discussion panel now has an "Export Conversation" button that dumps the full, chronological user↔AI chat (with idea title/description) as a clean Markdown file for feeding into another AI — raw dialogue, not a summarized digest (separate from the existing "Export Conclusions"). Backed by `GET /api/idea/:id/chat/conversation`; frontend `exportConversation()` builds the `.md` download. Also, the AI-derived discussion conclusions now seed the next "Continue Iteration" run, closing the discussion→conclusions→iteration loop.
- **FreeCAD 可视化对话** — 研创台、专利详情 AI 对话和 OA 讨论现可直接用自然语言创建或继续修改 FreeCAD 模型；图卡保留版本历史、默认假设和形状校验，并提供 PNG 预览及 FCStd/STEP 下载。设置页可检查和启动本机 FreeCAD；AionCAD 仍作为独立的本机 Rust HTTP 控制桥，不并入 InnoForge 仓库。
  FreeCAD visual chat: the idea workbench, patent-detail AI chat, and OA discussion can now create or explicitly continue revising FreeCAD models from natural language. Cards preserve revision history, assumptions, and shape validation, with PNG previews plus FCStd/STEP downloads. Settings can check and start the local FreeCAD installation; AionCAD remains a separate local Rust HTTP control bridge and is not copied into this repository.
- **内置 10 家主流 AI 服务商 + API 实时模型检测** — 预置 DeepSeek、商汤、智谱、通义千问、OpenAI、Kimi、豆包等主流服务商，保留自定义添加与「自动检测」按钮；模型列表不再硬编码，改为按当前选中服务商经 API 实时查询（`/api/ai/models?provider=`），切换服务商只更新当前项，不再出现「切到 DeepSeek 后商汤模型消失」的问题。商汤使用真实端点 `https://token.sensenova.cn/v1`，可查出 5 个真实模型（含支持看图的多模态模型）。
  Built-in 10 mainstream AI providers with API-driven model detection: presets for DeepSeek, SenseTime, Zhipu, Qwen, OpenAI, Kimi, Doubao and more, plus custom add and an "auto-detect" button. The model list is no longer hardcoded — it is fetched live per selected provider via `/api/ai/models?provider=`, so switching providers only updates the current one. SenseTime uses the real endpoint `https://token.sensenova.cn/v1` and returns 5 real models including vision-capable ones.
- **HTML 模板函数完整性静态扫描** — 新增 `check_html_functions.mjs`：编译前扫描所有模板内联事件（onclick 等）引用的函数是否都有定义，把「按钮在、函数没了」这类回归（42c726e / 9f1a14b 两次重构事故）拦截在编译前；配套 e2e 新增创意页功能完整性用例，AGENTS.md 固化为强制流程。
  HTML template function-integrity static scanner: `check_html_functions.mjs` verifies every inline event handler in all templates has a defined function before compiling, catching "button exists, function gone" regressions (the 42c726e / 9f1a14b redesign incidents) at build time; an e2e idea-page integrity case and AGENTS.md rules back it up.

### 修复 / Fixed
- **修复中文专利文本向量检索分词越界崩溃**（M-B / MB0，PR #38）— 旧实现对中文多字节字符按字节切片导致 panic，新实现按 Unicode 字符操作。
  Fixed panic in vector-search tokenization on Chinese multi-byte text (byte-index slicing → char-boundary safe).
- **修复超长中文 OA 讨论历史裁剪崩溃**（M-B / MB5，PR #45）— 旧切法按字节索引切片，对中文长讨论历史 panic；新写法按字符截断，零 panic。
  Fixed panic when truncating long Chinese OA discussion history (byte-index slicing → char-safe truncation).

### 改进 / Improved
- **OA 输入超长改为明确报错**（M-B / MB5，PR #45）— 超长时返回结构化错误并显示实际/上限字符数，不再静默丢弃超出部分。
  Oversized OA input now returns a structured error with actual/max char counts instead of silently truncating.
- **长对话关键事实走结构化传递**（M-B / MB5，PR #45）— 专利号、日期、权利要求等关键信息改走 system 层结构化字段，不再被历史摘要吞掉。
  Key facts in long discussions (patent numbers, dates, claims) are passed via structured system-layer fields, no longer lost in history compression.
- **全文抓取共用反爬冷却**（M-B / MB2，PR #44）— 富化与检索共用同一套冷却判断，被限流时不再重复出网。
  Full-text fetch and search share the same anti-scrape cooldown, preventing repeated outbound requests when rate-limited.

### 已知限制 / Known limitations
- 本地向量检索为字符 n-gram 相似度补充档，不构成语义理解能力；0 行向量时该档自动关闭并如实上报。
  Local vector search is a character n-gram similarity supplement, not semantic understanding; auto-disables and reports honestly when 0 embeddings exist.
- 历史存量专利未做向量与切片批量回填，仅新入库与新富化的记录生效。
  Historical patents are not batch-backfilled with vectors/chunks; only newly imported/enriched records are affected.

- **本地检索库进入在线降级链（断网可复检）**（M-A / MA4a，PR #22）— `/api/search/online` 的本地 FTS 兜底从此在 `attempts` 中如实记账（跑过即记 Success 并带命中数，本地查询出错记 Failed），诊断面板可见「本地库这一档」；在线全部失败或零命中时，此前检索/导入过的专利在断网状态下仍可经本地兜底复检。
  Local library joins the degradation chain (offline re-check): the local FTS fallback of `/api/search/online` is now honestly booked in `attempts` (Success with hit counts, or Failed on local errors) and visible in the diagnostics panel; when all online sources fail or return nothing, previously searched/imported patents remain re-checkable offline through the local tier.
- **申请人精确匹配**（M-A / MA4b，PR #23）— 检索请求新增 `assignee`（独立申请人过滤）与 `exact_assignee`（精确开关）：在线侧 Google Patents XHR 按开关下发裸值或引号精确参数（实测均上游真过滤），本地侧精确档把申请人模糊 `LIKE` 切换为等值匹配，可排除「XX研究院」类变体；两键缺省时出网 URL 与本地 SQL 与旧版逐字一致。「本人姓名可搜到自己名下专利」已有真实实例端到端取证（在线命中→入库→断网复检，MA6d）。
  Exact applicant matching: search requests accept `assignee` plus an `exact_assignee` switch — online, Google Patents XHR emits the bare or quoted exact `assignee=` parameter (both verified to truly filter upstream); locally, the exact tier swaps fuzzy `LIKE` for equality on the applicant field, filtering out near-variants like "…Research Institute". Omitting both keys keeps outbound URLs and local SQL byte-identical to before.
- **检索源级熔断冷却 + SerpAPI 超时收紧**（M-A / MA6a，PR #24）— 任一在线源命中配额/认证类失败即进入进程内冷却（Google XHR 120s、SerpAPI/EPO 300s、认证失败 900s），冷却期内该源被摘出降级链、零请求（打断「被 Google 封禁后越打封越久」的恶性循环），面板上按原登记顺序以 `Skipped` 原位呈现原因；全部源冷却时直接走本地兜底、出参形状不变。SerpAPI 单次超时 30s 收紧为 15s。
  Per-source circuit-breaker cooldown + tighter SerpAPI timeout: any online source failing with quota/auth errors enters an in-process cooldown (Google XHR 120s, SerpAPI/EPO 300s, auth 900s) during which it is taken off the chain with zero requests—breaking the "hit Google's 503 more, get banned longer" spiral—while the panel still shows it in place as `Skipped` with a reason; if every source cools down, requests fall straight back to the local tier with an unchanged response shape. SerpAPI's per-call timeout tightened from 30s to 15s.
- **专利号直查不再白烧付费配额；跨源拼接明确不做（裁决销账）**（M-A / MA6c，PR #26）— 专利号精确直查此前完全绕过冷却表：SerpAPI 刚被摘链仍会先替它白撞一发**付费** details；现与降级链同表同判据，SerpAPI 冷却中直查自动改走免费链路（只读冷却状态、不为直查伪造记账），诊断面板呈现与行为不再自相矛盾。同时裁决不做跨源结果拼接（现行链为并行发起、按登记顺序择单一胜者整份返回，结构上无第二份结果可合），同源去重能力保留在本地检索路径。
  Patent-number lookup no longer burns paid quota; cross-source merging formally ruled out: exact patent-number lookups previously bypassed the cooldown table, so right after SerpAPI was taken off the chain a lookup would still fire a **paid** details call; it now consults the same table and criteria and, while SerpAPI cools down, transparently falls to the free chain (read-only, no fabricated bookkeeping for the lookup path), ending the contradiction with the panel. Meanwhile the "merge results across sources" spec item is ruled out and retired: the chain returns the single winning source wholesale, so there is structurally no second result set to merge; same-source dedup stays in the local search path.
- **AI 成本落账闭环（routes 层 + claim_tree）** — 成本追踪此前仅 2 个落账点（通用对话、创意聊天），OA 答复、对比分析、创造性分析、风险评估、批量摘要、权利要求树等调用全部漏账。现统一经 `db.log_ai_call(&ai, 调用类型, idea_id, session_id)` 在每个成功调用点立即落账，落账点由 2 处扩至 **21 处**（`routes/ai.rs` 14、`routes/idea.rs` 5、`routes/upload.rs` 1、`pipeline/steps/claim_tree.rs` 1；其中 19 处新增——含补上 `compress_history` 历史压缩调用的漏记点，2 处为存量改接）。`save_cost_record_from_client` 收敛为 `log_ai_call` 的唯一内部封装，杜绝两条落账路径并存的串账风险；同时修复 idea-chat 把调用类型误填 provider 字段的错账，provider 现取真实服务商名。落账失败一律静默降级，不影响主流程。**已知限制**（登记于 4.3 计划文档）：流式 SSE 调用不解析 usage 无法落账；批量摘要按单次（最后一次调用）近似记账；pipeline 其余 LLM 步骤（扩展检索词、深度分析、行动计划、实验生成、OA 辅助答复）本批未接线。
  AI cost ledger now covers every non-streaming call site in the routes layer plus the claim-tree pipeline step: success paths call `db.log_ai_call(&ai, call_type, idea_id, session_id)` immediately, growing coverage from 2 sites to **21** (ai.rs ×14, idea.rs ×5, upload.rs ×1, claim_tree ×1 — 19 brand-new, including a previously unaccounted history-compression call, and 2 existing sites rewired). `save_cost_record_from_client` is folded into `log_ai_call` as its only internal helper so a single path owns ledger writes; fixes idea-chat mis-filling the call type into the provider column (provider now comes from the real provider name). Ledger failures degrade silently. Known limitations (tracked in the 4.3 plan doc): streaming SSE calls do not parse usage and stay unaccounted; batch summarize books one approximate call; the remaining LLM pipeline steps are not wired in this batch.
- **创意记忆接入对话推理** — 创意记忆（pipeline 自动沉淀 + 记忆面板手动维护的跨会话知识）此前只写不读，现已注入研创台对话的 system context：最多 20 条、共 2000 字符预算，按更新时间倒序截取；条目经转义并以 `<idea_memory>` 边界隔离，防止记忆内容被误认为用户指令。空记忆、无权限或读取失败时不注入，不影响原有对话流程。
  Idea memory now feeds the chat: cross-session knowledge (auto-persisted by the pipeline finalize step plus manually curated entries) is injected into the idea chat system context — up to 20 entries within a 2000-character budget, most recently updated first. Entries are escaped and wrapped in an `<idea_memory>` boundary so memory content cannot be mistaken for user instructions; empty/unreadable memory changes nothing.
- **静默截断显式化（数据完整性）** — 凡是要送入 AI 的文本（对比分析、创造性分析、OA 对比文件、创意讨论与结论、材料文本提取）在超出上下文上限时，不再静默截掉尾部，而是在送出的文本末尾追加「本段原文共 N 个字符，此处只送入前 M 个字符，其余 K 个字符未包含」的说明，并要求模型遇到被省略内容时明确说明材料不完整、禁止推测。新增 `truncate_for_ai()` 统一承担数据用途截断（显示/日志用途继续用 `safe_truncate*`）；`/api/upload/extract` 另外返回 `char_length` 与 `truncated` 字段，便于前端提示用户材料已被截断。
  Explicit truncation for AI-bound data: text sent to the AI (comparison, inventiveness, OA reference documents, idea discussion/conclusions, extracted material) is no longer silently trimmed when it exceeds the context limit. The delivered text now ends with a notice stating the original character count, how many characters were sent, and how many were omitted, and the model is told to flag incomplete material instead of guessing. A new `truncate_for_ai()` helper owns data-path truncation (display/log paths keep using `safe_truncate*`), and `/api/upload/extract` returns `char_length` and `truncated` so the UI can warn users.
- **抗幻觉：分场景温度策略 + 事实纪律** — 创作/发散讨论保持较高温度 0.6（不压抑创新）并加「创意与事实分离」条款（推测内容标注【推测】/【需核实】）；事实型任务降低温度（OA 讨论 0.35、普通对话 0.5、专利分析 0.2–0.3）并追加「事实纪律」条款：只引用材料中已有的内容，禁止编造法条、页码、对比文件记载。
  Anti-hallucination via per-scenario temperature + fact discipline: creative/divergent discussion keeps a higher temperature (0.6) with a "separate creativity from facts" clause marking speculation as 【推测】/【需核实】; fact-based tasks use lower temperatures (OA discussion 0.35, generic chat 0.5, patent analysis 0.2–0.3) plus a fact-discipline clause: cite only material actually provided, never fabricate statutes, page numbers, or prior-art disclosures.
- **Linear 式高级深色视觉升级** — 设计体系换用 Linear/Raycast 风：底色改为纯黑紫调（`#08080f`）、主色改为靛蓝紫（`#6366f1 → #a855f7` 渐变），圆角加大、新增紫调柔光，主按钮/卡片 hover/激活态全面同步；导航栏移回页面右侧。
  Linear-style premium dark visual upgrade: deep black-violet canvas (`#08080f`), indigo-violet accent gradient (`#6366f1 → #a855f7`), larger radii, violet glow shadows across buttons/cards/active states; sidebar navigation moved back to the right side.
- **前端全面重新设计** — 视觉风格从赛博毛玻璃改为精致深色专业风（GitHub/Linear 式克制深色 UI）：重写 `static/style.css` 为统一设计系统（色板/间距/圆角/阴影/字体 token + 公共组件库）；8 个页面模板（首页/搜索/专利详情/研创台/AI 对话/对比/设置/OA 答复）全部重构 HTML 骨架并删除散落的内联 `<style>`（样式收敛进公共 CSS）；侧边导航升级为品牌区 + SVG 图标 + 激活态；JS 依赖的 id 与功能 class 钩子全部保留，i18n/DOMPurify 机制不变。
  Full frontend redesign: replaced the cyber-glassmorphism look with a refined dark professional UI (GitHub/Linear style). Rewrote `static/style.css` as a unified design system (color/spacing/radius/shadow/type tokens plus a component library); refactored all 8 page templates (home/search/patent-detail/idea/AI-chat/compare/settings/OA-response) and removed scattered inline `<style>` blocks into shared CSS; upgraded the sidebar navigation with a brand header, SVG icons, and active states. All JS-dependent ids and functional class hooks were preserved; i18n/DOMPurify mechanisms unchanged.
- **搜索页 CDN 健壮性** — Chart.js 改为 `async` 加载，CDN 不可达时不再阻塞页面主体加载（统计图表仍按需可用）。
  Search-page CDN robustness: Chart.js now loads `async`, so an unreachable CDN no longer blocks page body rendering (charts remain available on demand).
- **防回归硬防线全量升级** — `check_html_functions.mjs` 升级为基线化扫描器，自动发现 `templates/` 下所有 HTML（未来新增页面零配置纳入），新增随代码提交的基线文件 `docs/functions-manifest.json`，拦截"整块功能消失"类回归（补齐静态扫描的原理盲区）；新增可提交的 `.githooks/`（pre-commit 钩子，core.hooksPath 指向、跨机器共享，克隆后一次设置生效）；CI（`.github/workflows/ci.yml`）新增 `lint`（HTML 扫描 + ESLint）和 `e2e`（Chromium + 起服务跑 54 项）强制关卡，push/PR 不过关无法合并；AGENTS.md 固化为强制流程并增加防扫描器/基线被篡改的禁止条款。
  Regression-prevention hard gates overhauled: `check_html_functions.mjs` is now baseline-driven with the commit-tracked `docs/functions-manifest.json`, auto-discovers every `templates/*.html` (future pages included with zero config), and catches "entire feature disappeared" regressions the static scan alone cannot see. Added commit-tracked `.githooks/` (pre-commit hook via core.hooksPath, shared across clones, one-time setup). CI gains mandatory `lint` (HTML scan + ESLint) and `e2e` (Chromium + server + 54 cases) jobs that block merge on failure. AGENTS.md codifies the flow and bans tampering with the scanner or baseline.
- **CI e2e 加固** — e2e 作业改为同时依赖 `test` 与 `lint`，避免 lint 红时白跑编译；chromium 在 CI 容器中以 root 运行时增加 `--no-sandbox`（仅 Linux）与 `--disable-dev-shm-usage` 参数，消除容器内浏览器起不来的隐患。
  CI e2e hardening: the e2e job now depends on both `test` and `lint` to avoid wasted builds when lint fails; Chromium gains `--no-sandbox` (Linux only) and `--disable-dev-shm-usage` flags so headless Chrome launches reliably inside root CI containers.
- **远端强制关卡闭环** — 新增 Gitee Actions 镜像（`.gitee/workflows/ci.yml`），与 GitHub 双远端同步运行 test/lint/e2e，杜绝只推 Gitee 时远端关卡失效；修复 schema 迁移版本测试（v23），让 `cargo test` 全量通过（159 通过 0 失败），远端 CI 真正变绿。
  Remote gate closed: added a Gitee Actions mirror (`.gitee/workflows/ci.yml`) running test/lint/e2e in sync with GitHub, so pushing only to Gitee no longer bypasses the remote gate; fixed the schema migration version test (v23) so `cargo test` passes fully (159 passed, 0 failed) and the remote CI goes genuinely green.
- **Agent 协作记忆体系** — 借鉴 taichuy/agentMemory 的方法论，在 AGENTS.md 新增协作记忆入口、Step 0b 记忆检索规则（只读与任务相关的记忆、检索到足够证据即停、与最新代码冲突时以可验证来源为准）和 Step 0c 记忆存储触发器（纠正/认可/边界澄清命中即记、既记纠正也记认可避免越来越保守）；新增 `docs/feedback.md` 承载用户反馈记忆，工具踩坑复用 `docs/errors.md`，与防篡改硬防线（CI + 钩子 + 基线）互补：硬防线防「改坏代码」，记忆规则防「重犯同类错误」。
  Agent collaboration memory system: borrowed the methodology from taichuy/agentMemory. AGENTS.md now has a memory entry block, Step 0b retrieval rules (read only task-relevant memory, stop once enough evidence is found, prefer the latest verifiable source on conflict) and Step 0c storage triggers (record corrections, affirmations, and boundary clarifications on the fly, capturing both to avoid over-conservatism). Added `docs/feedback.md` for user feedback memory; tool-pitfalls reuse `docs/errors.md`. Complements the anti-tampering hard gates: hard gates prevent broken code, memory rules prevent repeating the same mistakes.
- **Agent 记忆上下文自动注入** — 后端新增 `src/context.rs`，每次 AI 对话自动读取 `docs/feedback.md`、`docs/errors.md`、`docs/plans/STATUS.md`，汇编成有字符预算（≤6000 字符）的「项目记忆上下文」片段，注入 idea 聊天与通用聊天系统提示词；文件缺失时静默降级，不引入新依赖、不新增 unwrap。
  Agent memory context auto-injection: new backend `src/context.rs` reads `docs/feedback.md`, `docs/errors.md`, and `docs/plans/STATUS.md` on each AI turn, assembles them into a bounded (≤6000 chars) "project memory context" section injected into the idea-chat and generic-chat system prompts; gracefully degrades when files are absent; no new dependencies, no unwrap.
- **AI 使用统计与成本追踪** — 从 AI 响应自动解析 token 用量，按 idea / session / 模型 / 天四维统计调用次数、输入输出 token 与估算花费（v23 迁移扩展 `ai_cost_ledger` 表），设置页新增「AI 使用统计（近 30 天）」面板；同时修复 HEAD 处于「调用方已提交、被调用函数缺失」的非编译状态（补齐 `take_last_usage` / `save_cost_record_from_client` 等实现）。
  AI usage and cost tracking: auto-parse token usage from AI responses, aggregate calls/input-output tokens/estimated cost by idea, session, model and day (v23 migration extends `ai_cost_ledger`), with a new "AI Usage Stats (Last 30 Days)" panel on the settings page; also fixes HEAD's non-compilable state where the callers were committed but the callee functions were missing (restores `take_last_usage`, `save_cost_record_from_client`, etc.).
- **创意页附件 PDF 支持** — 聊天附件框新增 PDF 选择，上传后调用 `/api/upload/extract` 提取文本随消息发送给 AI。
  Idea-page attachment PDF support: the chat file picker now accepts PDFs, which are uploaded and extracted via `/api/upload/extract` before being sent with the message.
- **安全与质量加固** — 所有页面响应增加 `Cache-Control: no-cache` 等无缓存头（防浏览器缓存旧前端）；PDF/DOCX 提取增加 100 字符最低门槛（防空内容误判为成功）并记录提取日志。
  Security and quality hardening: all page responses now include `Cache-Control: no-cache` headers to prevent stale frontend caching; PDF/DOCX extraction now enforces a 100-char minimum and logs extract results.

### 修复 / Fixed
- **CI 绿色基线** — 修掉 GitHub/Gitee 两条流水线"历来即红"的四处根因：① `package-lock.json` 入库（此前 `npm ci` 在干净 runner 上必然 EUSAGE 失败，lint/e2e 两个 job 全挂），并改写 AGENTS.md §4.3 该条本意（禁的是前端构建工具链，开发工具依赖清单必须提交）；② clippy 1.98 收紧后 main 上就存在的 4 处红按惯用法最小修复（`iter_mut()`→`values_mut()`×3、去恒真 `.max(0)`），零逻辑变化；③ 新增 `rust-toolchain.toml` 钉住 1.98.0，门禁不再随工具链自动升级漂移；④ ESLint 10 不再读取 `.eslintrc.json`（该步骤因①从未真的执行过），规则等价迁移到 flat config 并修掉 `static/i18n.js` 两处真实 `no-redeclare`。另附仓库卫生：根目录 226 个调试产物（`_*.txt`/`_*.json`/`_*.py`/`.firecrawl/`）纳入 `.gitignore`，HTML 函数基线刷新消除长期"待刷新"提示。
  Green CI baseline: fixed the four root causes that had the GitHub/Gitee pipelines red since inception — (1) committed `package-lock.json` (`npm ci` was guaranteed to fail with EUSAGE on a clean runner, killing both the lint and e2e jobs) and reworded AGENTS.md §4.3 accordingly (what is banned is a frontend build toolchain; dev-tool manifests must be committed); (2) repaired the 4 clippy 1.98 findings already red on main via idiomatic minimal edits (`iter_mut()`→`values_mut()` ×3, dropped a tautological `.max(0)`), zero logic change; (3) added `rust-toolchain.toml` pinned to 1.98.0 so gates no longer drift with toolchain upgrades; (4) migrated ESLint to flat config (ESLint 10 ignores `.eslintrc.json`, and that step had never actually run because of (1)) plus fixed two genuine `no-redeclare` findings in `static/i18n.js`. Repo hygiene rides along: 226 root-level debug artifacts are now ignored and the HTML function baseline manifest refreshed with zero functions removed.
- **创意页功能完整性恢复** — 两次前端重构误删的功能全部对比 v0.7.2 找回：12 个核心函数（状态显示/概览渲染/报告切换/讨论导出等）、会话删除、快速滚动到底、粘贴图片、TXT 文本附件随消息传给 AI；证据链/权利要求树/关键发现/特征卡片 4 个标签页恢复数据加载（字段名与 API 对齐）；概览标签页现在渲染完整分析正文与检索结果；证据 API 路由补齐（`/api/idea/:id/evidence` 曾在 `src/common.rs` 缺失导致 404）。e2e 全量 54/54 PASSED。
  Idea-workbench feature restoration: everything lost in the two frontend redesigns was recovered by diffing against v0.7.2 — 12 core functions (status display/overview render/report switch/discussion export etc.), conversation delete, scroll-to-bottom, paste-image, and TXT text attachments reaching the AI. Evidence/claim-tree/findings/feature-card tabs load data again (field names aligned with the API); the Overview tab now renders the full analysis body and search results; the evidence route (`/api/idea/:id/evidence`) missing from `src/common.rs` (404) was re-registered. E2E suite: 54/54 PASSED.
- **FreeCAD 启动与续改可靠性** — InnoForge 会串行化并发启动、校验 AionCAD API 身份和产物导入根目录，并在专家 CAD 简报失败时保留完整原始指令回退；新绘图不再误接到上一模型，只有用户点击“继续修改”才建立父版本关系。
  FreeCAD startup and revision reliability: InnoForge serializes concurrent startup, verifies the AionCAD API identity and artifact import root, and preserves the complete original instruction as fallback when an expert CAD brief fails. A new drawing no longer attaches to the previous model; only an explicit “Continue” action creates a parent revision.
- **FreeCAD 审查阻断项** — 启动超时后增加冷却状态，防止后台 FreeCAD 尚在连接时重复拉起；重试固定使用失败请求的完整快照，聊天区域重绘后恢复 CAD 历史；CAD 提示词边界转义，设置页不再因状态检查自动启动程序，并支持保存 AionCAD 工作目录与自动启动开关。
  FreeCAD review blockers: startup cooldown prevents duplicate launches while a timed-out background FreeCAD is still connecting; retry uses the immutable failed-request snapshot; CAD history survives chat re-rendering; prompt boundaries are escaped; status checks no longer start local processes; and the settings page persists the AionCAD workspace plus auto-start preference.
- **专利详情导航激活态** — 详情页无独立导航项时，侧边导航激活态映射到「搜索」页，避免无高亮。
  Patent-detail nav active state: the sidebar now highlights "Search" on detail pages that have no dedicated nav entry.
- **论点看板初始隐藏** — OA 页论点看板初始隐藏改由内联 `display` 控制，与 JS 显隐逻辑一致，避免 CSS `display:none` 覆盖 JS 的显示操作。
  Argument-board initial visibility: the OA argument board is now hidden via inline `display` so JS visibility toggles are not overridden by CSS.
- **OA 讨论附件随消息发送** — 修复附件在发送前被提前清空导致图片/base64 永不随消息传给 AI 的问题，改为使用缓存值构建请求。
  OA discussion attachments now send with messages: pending file data is read from the cached value instead of a slot cleared before the request is built.
- **创意讨论 TXT 附件正文传入 AI** — 修复创意工作台讨论区上传 TXT 文件后 AI 回复「没有收到文件内容」的链路断裂：前端发送前用 `FileReader` 读取 TXT 全文并放入 `attachments` 字段（含文件名与正文，队列/重试完整携带）；后端新增 `TextAttachment` 和 `IdeaChatRequest` 契约，用 `<user_input>`/`<untrusted_text_attachments>` 边界隔离防注入，校验附件数 ≤5、总大小 ≤200KB，聊天历史只存文件名不存正文（省 DB）；页面仅接受纯文本文档（.txt/.md/.csv/.json/.xml/.yaml）和图片，PDF/DOCX 明确拒绝避免假成功。
  Idea-discussion TXT attachment now reaches AI: fixed the broken chain where uploading a TXT in the idea-workbench discussion yielded "no file content received". Frontend now reads the full TXT via FileReader and sends it in an `attachments` field (name + content, preserved across queue/retry); backend adds `TextAttachment` and `IdeaChatRequest` types, isolates content with `<user_input>`/`<untrusted_text_attachments>` tags to prevent prompt injection, enforces ≤5 files and ≤200KB total, and stores only file names in chat history. Only plain text and images are accepted; PDF/DOCX are explicitly rejected to avoid false-success.
- **历史讨论恢复入口安全化** — 历史讨论列表的 `discussion_id` 改为 `data-id` 属性 + `getAttribute` 读取，不再拼接进 `onclick` JS 字符串字面量，消除注入面；同时修复悬停事件 `onmouseleave` 的语法错误。
  History-discussion recovery hardened: `discussion_id` now travels via a `data-id` attribute read with `getAttribute` instead of being interpolated into an inline `onclick` string, removing the injection surface; the `onmouseleave` attribute syntax error was also fixed.

## [v0.7.4] - 2026-07-17

### 新增 / Added
- **OA 答复书专业论证约束** — 答复书生成现实际启用中国专利代理师级系统指令，逐项按“审查意见概述—申请人答复—证据出处—论证结论”组织；创造性论述须明确区别特征、技术效果、技术问题和缺少结合动机。讨论记录只作为待核对证据，材料不足时标注待申请人/代理人确认，禁止编造技术特征、对比文件记载、页段号或法条。
  OA response-letter professional reasoning constraints: generation now actually enables a China patent-agent-level system instruction and structures each response as “examiner position — applicant response — evidence source — conclusion.” Inventiveness arguments must identify distinguishing features, technical effects, technical problems, and why there was no motivation to combine. Discussion records are only evidence to be verified; insufficient material is marked for applicant/agent confirmation, and the model must not invent technical features, prior-art disclosures, page/paragraph references, or legal provisions.
- **OA 完整讨论记录导出** — OA 讨论区新增纯本地 Markdown 导出，保留起始上下文、每轮用户/AI 原文、角色和 ISO 时间戳；导出不发起 AI 请求，且能安全保留含 Markdown 反引号的原文
  OA full discussion-record export: a local-only Markdown export preserves the initial context, every user/AI source message, role, and ISO timestamp; it makes no AI request and safely retains source text containing Markdown backticks

### 安全修复 / Security Fixes
- **专利图片代理响应边界** — 图片代理现在禁用环境代理、仅接受 PNG/JPEG/GIF/WebP/BMP/AVIF 等安全栅格图片 MIME，拒绝缺失类型、SVG 与 HTML；通过声明长度预检和流式累计双重限制，将单张上游图片限制为 20 MiB，且不再为每次响应泄漏 MIME 字符串
  Patent image-proxy response boundaries: the proxy now disables environment proxies, accepts only safe raster image MIME types (PNG/JPEG/GIF/WebP/BMP/AVIF), rejects missing types, SVG, and HTML, and enforces a 20 MiB per-image limit via both declared-length and streamed-body checks without leaking a MIME string per response
- **本地上传 PDF 文件签名校验** — 四个本地 PDF 上传入口现在都会在保存文件、调用解析器、OCR 或视觉兜底前验证首 1024 字节内的 `%PDF-` 签名，拒绝仅伪装为 `.pdf` 的文本或 HTML；专利专用提取入口对直传和远程下载汇合后的内容统一复检
  Local PDF-upload signature validation: all four local PDF ingress paths now require a `%PDF-` signature within the first 1024 bytes before storage, parsing, OCR, or vision fallback. Text or HTML merely named `.pdf` is rejected, and the patent-specific extractor revalidates both direct-upload and remote-download bytes at their shared boundary
- **AI 提示词输入边界** — 聊天历史现仅接受 `user` 和 `assistant` 角色，拒绝客户端伪造的 `system`/未知角色；专利记录、联网搜索、OA 材料、讨论记录和用户自定义角色偏好均以不可逃逸的 `<user_input>` 数据边界传给 AI。原始自定义角色不再拥有系统指令权限，服务端预设角色保持可用
  AI prompt input boundaries: chat history now accepts only `user` and `assistant`, rejecting client-forged `system` or unknown roles. Patent records, web results, OA material, discussion records, and raw custom role preferences use non-escapable `<user_input>` data boundaries; raw custom roles no longer have system-instruction authority while server presets remain available

### 修复 / Fixed
- **发布门禁与五平台资产** — Release workflow 恢复 Linux x86_64/ARM64、macOS x86_64/ARM64、Windows x86_64 五目标打包，校验标签、Cargo 版本与 CHANGELOG 一致性，按标签精确生成发布说明，并在五项资产齐全后公开 GitHub Release；Gitee 同步支持已有 Release 复用。深度门禁同步修复 HTTP 状态遗漏、旧工作树路径、超时过短和过宽失败词判断。
  Release gates and five-platform assets: the workflow restores Linux x86_64/ARM64, macOS x86_64/ARM64, and Windows x86_64 packages; validates tag/Cargo/changelog consistency; extracts notes for the exact tag; and publishes the GitHub Release only after all five assets exist. Gitee synchronization reuses an existing release. The depth gate now includes HTTP status, uses the current worktree, allows production timeout tiers, and avoids overly broad failure tokens.
- **创造性分析上传文本兼容** — `/api/ai/inventiveness-analysis` 现在与接口约定一致，可直接接收上传文本形式的“我的专利”，不再错误地只接受本地数据库专利 ID；专利对比、创造性分析和 OA 答复输出补充可核验的依据、风险、建议与结论要求。
  Inventiveness uploaded-text compatibility: `/api/ai/inventiveness-analysis` now accepts uploaded subject-patent text as documented instead of incorrectly requiring a local database ID. Compare, inventiveness, and OA outputs also require auditable evidence, risks, recommendations, and conclusions.
- **Google 认证状态原子持久化** — gcloud CLI、ADC 文件、OAuth 授权码交换及后台 Token 刷新统一通过 `persist_google_auth_state()` 在单个 SQLite 批量事务中持久化认证状态，事务提交成功后才更新运行时内存。OAuth 初次授权原子保存 access token、expiry、refresh token 与 oauth 认证模式；gcloud/ADC 模式切换会明确清除遗留的 OAuth refresh token 并写入 gcloud 模式；后台 Token 刷新仅替换 access token 和 expiry，不更改 refresh token 或认证模式。
  Google authentication-state atomic persistence: gcloud CLI, ADC-file, OAuth authorization-code exchange, and background token refresh now persist authentication state in one SQLite batch transaction via `persist_google_auth_state()` before updating runtime memory. Initial OAuth atomically saves access token, expiry, refresh token, and oauth mode; gcloud/ADC mode switches clear a stale OAuth refresh token and write gcloud mode; background refresh replaces only access token and expiry, preserving refresh token and mode.
- **OA 讨论记录导出入口回归**：分析后动态讨论面板现在直接提供“导出完整讨论记录”按钮；完成一轮 AI 回复后自动显示。导出包含 OA 原文、已确认分析、每轮用户/AI 原文及时间，不再依赖旧讨论面板中隐藏的按钮。
  OA discussion-record export entry regression: the post-analysis dynamic discussion panel now directly offers an “Export Full Discussion Record” button, appearing after the first AI reply. The export includes the OA source, confirmed analysis, every user/AI message, and timestamps without relying on buttons hidden in the legacy discussion panel.
- **OA 表格完整显示与 Word 原生表格导出**：OA 分析/讨论结果中的长 Markdown 表格改为置于独立横向滚动区，单元格支持自动换行，不再被结果面板裁剪；导出 Word 时会识别规范的 Markdown 表头、分隔行和数据行，生成带表头底纹、自动换行的原生 Word 表格，而非竖线文本。
  OA complete table display and native Word-table export: long Markdown tables in OA analysis/discussion results now use a dedicated horizontal scroll area with wrapping cells, preventing clipping. Word export recognizes standard Markdown headers, separators, and rows and creates a native Word table with shaded headers and wrapping cells instead of pipe-delimited text.
- **OA 分析后答复书入口回归**：普通分析接口成功时现在与流式分支统一进入讨论视图，分析完成后固定显示“生成意见陈述书”按钮；不再因接口路径不同而遗漏入口。
  OA response-letter entry regression: successful regular analysis now enters the same discussion view as the streaming branch, keeping the “Generate Response Letter” button visible after analysis regardless of which API path returned.
- **OA Word 正文空白**：修复 DOCX 主文档 XML 多余段落闭合标签导致 Word 修复后丢弃正文的问题，补充标准页面节属性，并增加正文保留回归测试。
  OA blank Word body: fixed an extra paragraph-closing tag that caused Word repair to discard the body, added standard section properties, and added a regression test that verifies response text remains in the DOCX document XML.
- **OA 导入讨论、结果面板与 Word 导出**：导入讨论面板补回 AI 消息容器，AI 回复不再无声丢失；生成结果遮罩提供明确关闭按钮；Word 导出改为保留完整正文、显式传入触发按钮并延后释放下载文件，避免空白导出。
  OA imported discussion, result panel, and Word export: the imported-discussion panel restores its AI-message container so replies are no longer silently lost; generated-result overlays have an explicit close button; Word export preserves the full body, receives its triggering button explicitly, and delays URL cleanup to avoid blank downloads.
- **OA 权利要求修改建议**：生成意见陈述书时会附带逐项“修改前要点、建议修改文本、修改理由及依据”；材料不足时明确要求申请人确认，不编造技术特征或法条。
  OA claim-amendment suggestions: generated response letters now include per-claim prior points, suggested text, reasons, and basis; insufficient material is marked for applicant confirmation rather than inventing technical features or legal provisions.
- **OA 正常讨论流程的答复书入口**：分析完成后的“生成意见陈述书”改为在分析摘要下方固定可见，同时保留第五部分和讨论区后的入口；生成成功后可在第五部分直接导出 Word。
  OA response-letter entry in the normal discussion flow: “Generate Response Letter” is now sticky below the analysis summary while retaining the Section 5 and post-discussion entries; after generation, Word export is directly available in Section 5.
- **OA 答复书流式正文与导出**：前端现兼容标准 SSE `data:` 事件格式并保留换行，避免完整 AI 答复在浏览器中被丢弃而显示空白或无法导出；生成结果过短时会阻止空白导出并提示用户。OA 讨论 v17 迁移同时改为幂等执行，重复初始化数据库不再因 `oa_text` 列重复而失败。
  OA response-letter streaming and export: the frontend now accepts standard SSE `data:` events and preserves line breaks, preventing complete AI responses from being discarded in the browser and exported blank. An undersized result is blocked with a user-facing message. The v17 OA-discussion migration is also idempotent, so database reinitialization no longer fails on a duplicate `oa_text` column.
- **SerpAPI 多 Key 原子保存** — 验证后的 SerpAPI Key 替换现在在同一 SQLite 事务中清空旧的兼容键位并写入全部新键；任一数据库失败会回滚、返回友好错误，并保持运行时搜索配置不变。事务成功后，`.env` 仅作逐项告警的桌面备份。
  Atomic multi-key SerpAPI saves: validated replacements now clear legacy slots and write all new keys in one SQLite transaction. Any database failure rolls back, returns a friendly error, and leaves the running search configuration unchanged. After commit, `.env` is only a per-key warning-logged desktop backup.
- **AI 配置原子保存** — 设置页保存 AI 配置时，全部 8 个主存储项现在在同一 SQLite 事务中写入；任一写入失败会回滚、返回友好错误，并保持当前运行中的内存配置不变。仅在事务成功后更新内存配置；`.env` 继续作为可失败但会记录日志的桌面备份。
  AI configuration atomic persistence: all eight primary settings now save in one SQLite transaction. A failed write rolls back, returns a friendly error, and leaves the running in-memory configuration unchanged. Memory updates only after commit; `.env` remains a best-effort desktop backup with warning logs on failure.
- **SerpAPI Key 保存的数据完整性** — 设置页不再静默丢弃无效 SerpAPI Key 后清空既有配置。缺失/非数组、超过 5 个、空白、过短、非法字符、未知或歧义掩码会在任何清空或写入前返回可理解的错误；空数组仍明确表示用户主动清空，合法掩码可安全还原。
  SerpAPI Key save integrity: settings no longer silently drop invalid SerpAPI keys and then clear the existing configuration. Missing/non-array, over-limit, blank, short, malformed, unknown-mask, or ambiguous-mask input returns a clear error before any clearing or write; an empty array remains an explicit user-requested clear, and valid masks are safely restored.
- **正则初始化的受控错误处理** — 创意报告的行内 Markdown、专利说明书 HTML 清理和法律状态页面解析不再使用生产路径 `expect()`。正则继续缓存；若内部初始化异常则记录诊断并返回已转义文本或受控错误，避免请求 panic。补充 Markdown 格式渲染与 HTML 输入转义回归，防止调整转义职责时引入 XSS 回退。
  Controlled regex-initialization failures: inline Markdown in idea reports, patent-description HTML cleanup, and legal-status page parsing no longer use production-path `expect()`. Regexes remain cached; an unexpected initialization failure is logged and returns escaped text or a controlled error instead of panicking. Markdown rendering and HTML-escaping regressions prevent an XSS fallback while moving escaping responsibility.
- **DOCX 导出错误处理与 XML 转义** — OA 意见陈述书导出不再在 ZIP 写入失败时 panic；所有写入失败会记录服务端诊断信息并向用户返回可理解的导出失败提示。专利号、申请人、审查意见类型和答复正文均会按 XML 文本节点转义，避免特殊字符损坏 Word 文档结构。
  DOCX export error handling and XML escaping: OA response-letter export no longer panics when ZIP writing fails; failures are logged server-side and returned as a friendly export error. Patent number, applicant, office-action type, and response text are XML-escaped as text nodes so special characters cannot corrupt the Word document.
- **移动端嵌入服务生命周期** — Android/iOS FFI 启停入口不再因 Tokio 运行时创建、线程创建或服务器状态锁失败而 panic；重复启动会明确拒绝且保留原服务句柄，关闭操作在释放状态锁后再等待线程退出
  Mobile embedded-server lifecycle: Android/iOS FFI start and shutdown no longer panic on Tokio runtime creation, thread creation, or server-state lock failure. Duplicate starts are explicitly refused without replacing the original handle, and shutdown waits for the thread only after releasing the state lock
- **AI 单次调用时限** — 聊天、分析、增强处理、默认 HTTP、多模态与流式 OA 调用现统一受 60 秒上限约束；现有重试与用户友好的超时错误保留，但不会让一次请求等待数分钟
  AI single-call timeout: chat, analysis, enrichment, default HTTP, multimodal, and streaming OA calls now share a 60-second ceiling. Existing retries and user-friendly timeout errors remain, but a request can no longer wait for minutes
- **D 盘运行期 PDF 临时文件** — PDF 解析、视觉回退、OCR 和 MinerU 不再使用 Windows 系统临时目录；文件现在以不可预测的 UUID 名称在项目 `data/runtime-temp` 下独占创建，并由作用域守卫在成功、失败和提前返回时清理。`pdftotext` 直接捕获标准输出，Umi-OCR 不再写入未使用的副本
  D-drive runtime PDF temporary files: PDF extraction, vision fallback, OCR, and MinerU no longer use the Windows system temp directory. UUID-named files are created exclusively under project `data/runtime-temp` and cleaned by a scope guard on success, failure, and early return; `pdftotext` captures stdout directly and Umi-OCR no longer writes an unused copy
- **远程专利 PDF 下载安全** — 从专利记录下载 PDF 时，现仅允许 HTTPS 主机名、默认
  443 端口和无凭据 URL；服务会校验并固定公网 DNS 结果、禁用代理和重定向、拒绝非
  2xx/超过 20 MB/非 PDF 响应，防止 SSRF、DNS 重绑定和内存耗尽
  Remote patent-PDF download security: only HTTPS hostname URLs on the default port without
  credentials are accepted; public DNS answers are validated and pinned, proxies and redirects
  are disabled, and non-2xx, oversized, or non-PDF responses are rejected to prevent SSRF,
  DNS rebinding, and memory exhaustion
- **OA 导出语义澄清** — 原“导出结论”实际会调用 AI 生成二次摘要，现改名为“AI 总结结论”，并与可审计的完整原始记录导出分开
  OA export semantics clarified: the former “Export Conclusions” action actually invokes AI to generate a second summary; it is now labelled “AI Summary” and separated from the auditable full-source-record export
- **搜索页 PDF 初始化顺序** — 将 `updatePdfFileList()` 移至其定义之后执行，消除搜索页加载时的 `ReferenceError`，不改变已保存 PDF 元数据的恢复逻辑
  Search-page PDF initialization order: `updatePdfFileList()` now runs after its definition, eliminating the load-time `ReferenceError` without changing persisted-PDF restoration
- **专利图片代理 SSRF 防护** — 图片 URL 改用结构化解析，限制 HTTPS、精确白名单主机和默认端口，禁止凭据与自动重定向；保留合法签名图片链接的路径和查询参数
  Patent image-proxy SSRF hardening: image URLs now use structured parsing with HTTPS, exact-host, and default-port restrictions; credentials and redirects are blocked while valid signed-image paths and queries are preserved
- **本地服务 CORS 边界** — 移除全开放跨域来源；默认仅允许本机 `127.0.0.1:3000` 与 `localhost:3000`，移动端或桌面壳的额外来源可通过 `INNOFORGE_CORS_ORIGINS` 显式配置
  Local-service CORS boundary: removed open cross-origin access; only local `127.0.0.1:3000` and `localhost:3000` are allowed by default, while mobile/desktop-shell origins can be explicitly configured with `INNOFORGE_CORS_ORIGINS`
- **OA 后端数据完整性** — OA 讨论和答复书生成不再为控制上下文而静默截断原文；超出明确容量时返回带字段、实际字符数和上限的可见错误，并按 Unicode 字符计数
  OA backend integrity: discussion and response-letter flows no longer silently truncate source material; oversized inputs return a visible field-specific Unicode-character capacity error
- **OA AI 上下文数据完整性** — 移除 OA 修改校验和讨论流程中 6 个前端正文截断表达式，覆盖审查意见、本专利、对比文件和既有分析结果，避免长材料在提交 AI 前静默丢失
  OA AI context integrity: removed six frontend body truncations from amendment checking and discussion flows so office actions, the subject patent, references, and existing analysis reach AI requests intact
- **Windows 启动脚本解析** — 修复 `start.bat` debug 构建分支中未转义圆括号导致的 CMD 解析错误，快捷方式现在可以完成编译并启动服务
  Windows launcher parsing: removed unescaped parentheses from the debug build echo line so the `start.bat` shortcut can compile and start the server

### 测试 / Tests
- **八页面浏览器回归矩阵** — `e2e_test.mjs` 扩展至 42 项无副作用真实浏览器检查，覆盖 8 个用户页面的 HTTP、关键节点、浏览器异常、失败请求和本地交互；专利详情同时支持有数据与空库 404 的受控分支，OA 长文本完整性和接口参数校验仍受覆盖
  Eight-page browser regression matrix: `e2e_test.mjs` now has 42 side-effect-free browser checks covering HTTP, critical nodes, browser errors, failed requests, and local interactions across all eight user pages; patent detail supports both populated and empty-library 404 branches while OA long-payload integrity and endpoint validation remain covered
- **OA 可重复端到端回归** — 新增仓库内 `e2e_test.mjs`，覆盖首页/OA 页面加载、审核修改方案接口连通性，以及超长 OA 请求体尾部标记保留；脚本不调用真实 AI 服务
  Reproducible OA E2E regression: added repository-owned `e2e_test.mjs` covering home/OA loading, amendment-check connectivity, and long-payload tail preservation without calling a real AI service

## [v0.7.3] - 2026-07-04

### 修复 / Fixed
- **DeepSeek reasoning_content 兼容** — DeepSeek v4-flash 流式 SSE 将文本放在 `delta.reasoning_content` 而非 `delta.content`，服务端 SSE 解析器只读取 `content`，导致讨论/分析等流式调用返回空内容。`ResponseMessage` 新增 `reasoning_content` 字段，SSE 解析器增加 `reasoning_content` 兜底
  DeepSeek streaming SSE compatibility: added `reasoning_content` fallback in both struct deserialization and streaming parser

- **OA 渲染乱码根因修复** — DeepSeek API 请求缺失 `max_tokens` 导致默认 4K 截断，流式输出被切断后浏览器显示 `*`/`D`/`★` 乱码。`src/ai/chat.rs` 流式请求补全 `"max_tokens": 16384`，彻底解决截断问题
  OA garbled text root cause fixed: missing `max_tokens` in DeepSeek requests caused 4K truncation; added `max_tokens: 16384` to all streaming calls

- **DOMPurify 崩溃修复** — `static/purify.min.js` 文件损坏（18KB，缺少函数体）导致 `DOMPurify.sanitize()` 调用报 `Uncaught SyntaxError`，OA 页面 JS 整块不执行。重新下载完整版（21KB + sourcemap）替换
  DOMPurify crash fixed: corrupted `purify.min.js` (18KB, missing function body) caused `SyntaxError` on entire OA page JS; replaced with complete version (21KB + sourcemap)

- **OA 上下文扩容** — `src/ai/patent.rs` OA 分析与讨论截断上限从 120K/80K/120K 提升到 300K/200K/300K，确保长 OA 分析不丢上下文
  OA context expanded: truncation limits raised from 120K/80K/120K to 300K/200K/300K for complete analysis

### 改进 / Improved
- **讨论 SSE 解析增强** — `sendOADiscussion()` 统一使用 `event:` 行解析模式（与 `doOAAnalysis()` 一致），更稳定地处理 SSE error/done 事件
  Discussion SSE parser enhanced: consistent `event:` line handling across all streaming functions

- **讨论传入 `oa_type`** — 讨论 API 请求增加 `oa_type` 字段，提供更丰富的上下文给 AI
  `oa_type` field added to discussion API requests for richer AI context

### 新增 / Added
- **Fusion 多模型辩论引擎** — 支持多模型协同辩论，流水线每步独立模型配置，输出格式校验，S.U.P.E.R 架构规范写入 CLAUDE.md
  Fusion multi-model debate engine: multi-model collaboration, per-step model config, output format validation, S.U.P.E.R architecture spec in CLAUDE.md

---

## [v0.7.2] - 2026-07-01

### 新增 / Added
- **SenseNova V6.7 Flash Lite / DeepSeek V4 Flash 模型支持** — 设置页新增 SenseNova 6.7 Flash Lite 和 DeepSeek V4 Flash 模型选项，同时更新 SenseNova 模型标签（Flash/Turbo/Pro/Ultra → Flash Lite/Flash/Turbo/Pro）
  New model support: SenseNova 6.7 Flash Lite, DeepSeek V4 Flash; SenseNova model labels updated
- **OA 答复 Markdown 无分隔行表格支持** — `office_action_response.html` 模板升级 Markdown 渲染器，支持不含分隔行的表格语法，兼容更多 AI 输出格式
  OA response template: Markdown renderer enhanced to support separator-less tables
- **OA 答复增强规划文档** — `docs/plans/oa-response-enhancement.md` 新增 P0-P3 规划（docx 导出 / 全流程持久化 / 拆条分析等）
  OA enhancement roadmap document added (P0-P3 planning for docx export, persistence, structured analysis)

### 改进 / Improved
- **JS 错误屏障系统** — 全站 8 个页面引入全局 JS 错误屏障，统一拦截运行时错误并显示友好提示，杜绝白屏/黑屏
  Global JS error barrier across all 8 pages — catches runtime errors with user-friendly messages, no more blank screens
- **DOMPurify 全局保护** — 将 DOMPurify 初始化移至 `i18n.js` 全局模块，覆盖全部 8 个页面，新页面不再需要单独加保护
  DOMPurify protection centralized in `i18n.js`, covers all 8 pages automatically
- **Puppeteer 端到端测试** — 新增 Puppeteer 测试框架 + 基础页面加载测试，为后续自动化回归测试奠基
  New Puppeteer test framework with basic page-load tests for E2E regression testing
- **ESLint 代码规范** — 新增 package.json + ESLint 配置，JS 代码规范检查工具链
  ESLint config added for JavaScript code quality enforcement
- **start.bat debug 加速** — 调试模式使用 `cargo run` 而非 `cargo build --release`，启动速度大幅提升
  start.bat debug mode uses `cargo run` instead of `cargo build --release` for faster startup
- **AI 上下文预览大幅提升** — claims 预览上限从 3K→8K、content 从 2K→15K、description 从 3K→30K，让 AI 获取更完整的专利上下文提高分析质量
  AI context window expanded: claims 3K→8K, content 2K→15K, description 3K→30K for richer patent context
- **流式 debug 日志** — `chat.rs` 新增首块日志和 total_chars 追踪，便于排查流式响应异常
  Streaming debug logging: first-chunk log + total_chars tracking for easier streaming diagnostics
- **区别特征标记优化** — 专利分析结果中区别特征标记从 ✅ 改为 ★，更醒目直观
  Distinguishing feature marker changed from ✅ to ★ for better visual clarity
- **Google Patents 回捞增强** — 回捞逻辑优化，专利号提取和格式化更加健壮
  Google Patents refetch improvements: more robust patent number extraction and formatting
- **AI 上下文 10 倍扩容** — `patent.rs` 3 函数 6 处 `safe_truncate` 上限提升（30K→300K / 20K→200K / 60K→600K），`ai.rs` 10 处 `.take()` 预览上限同步放大（5K→50K / 15K→150K / 20K→200K），AI 能获取完整专利全文
  AI context expanded 10x across patent analysis pipeline (30K→300K chars etc.) for complete patent document access
- **GitFlow 分支策略** — 切换为 main/dev/feature 分支模型，main 受保护需 PR 合并，CI 覆盖 dev 分支
  GitFlow branch strategy adopted: main protected (PR only), dev with CI, feature branches
- **分离 Gitee remote** — 修复 origin 同时推 GitHub+Gitee 的配置问题，origin 专推 GitHub
  Separated Gitee remote from origin to fix dual-push configuration issues

### 修复 / Fixed
- **patent_detail 页全部按钮失效** — `const box` 与 `var box` 命名冲突导致 JS 整块不执行，修复后按钮正常响应
  All patent_detail page buttons were dead due to `const box` vs `var box` naming conflict; fixed
- **patent_detail 标签页与按钮全部失效** — JavaScript 加载顺序问题导致标签页切换和操作按钮全部失灵，修复 DOM 就绪检测
  Fixed JavaScript load order issue causing tab switching and action buttons to fail
- **PDF 导出图片兜底** — 专利 PDF 导出时若图片 URL 不存在，不再崩溃，改为嵌入 PDF 链接文本
  PDF export image fallback: when image URL is missing, embeds PDF link text instead of crashing
- **Umi-OCR 异步 + 所有权修复** — Umi-OCR 调用中异步处理不当导致所有权错误，修复 reqwest multipart 特性补全
  Umi-OCR async + ownership fix; reqwest multipart feature flag completed
- **search 页 PDF 上传错误屏障** — `updatePdfFileList` 未定义时加入错误屏障忽略，防止干扰其他功能
  Error barrier for undefined `updatePdfFileList` on search page
- **未使用变量警告** — `upload.rs` 中 `tmp_pdf_str` 加 `_` 前缀消除 clippy 警告
  Unused variable warning in upload.rs fixed (`tmp_pdf_str` → `_tmp_pdf_str`)
- **OA 错误信息被覆盖** — SSE 流式错误后 `showError` 被通用"分析失败"覆盖，改 `} else if (!errored)` 保留详细错误
  OA error message overwrite bug fixed: detailed error no longer replaced by generic "分析失败"

### 文档 / Documentation
- **防回退机制** — CLAUDE.md 验证强化 + errors.md 复盘补录，防止已修复问题重新出现
  Anti-regression documentation: enhanced CLAUDE.md verification rules + errors.md retrospective records

---

## [v0.7.0] - 2026-06-26

### 新增 / Added
- **AI 对话角色预设系统** — 新增 5 种角色预设（专利审查专家、OA 答复专家、权利要求分析师、发明人头脑风暴），用户可在 AI 对话侧边栏切换角色，AI 回复风格和专业知识自动适配。支持自定义 system_prompt 传入
  AI chat role preset system: 5 presets (Patent Examiner, OA Expert, Claim Analyst, Inventor Brainstorm) with auto-adapted response style and expertise; custom system_prompt support
- **MCP 服务器新增 3 个专利分析工具** — `patent_threat_assessment`（X/Y/A 威胁分类）、`patent_claim_chart`（权利要求逐项对照表）、`patent_multi_compare`（3+ 专利多维对比矩阵）
  3 new MCP tools: threat assessment (X/Y/A classification), claim chart (element-by-element mapping), multi-compare (3+ patents)
- **专利威胁评估 API** — 后端 `/api/ai/threat-assessment`，批量评估多篇对比专利的威胁等级，输出威胁矩阵 + 组合威胁分析 + 答辩策略
  Threat assessment API: bulk X/Y/A classification with similarity matrix and response strategy
- **权利要求对照图表 API** — 后端 `/api/ai/claim-chart`，逐元素映射权利要求到对比文件，含等效/等同分析
  Claim chart API: element-by-element mapping with equivalency analysis
- **流水线新增第 16 步：OA 答复辅助分析** — `GenerateOaResponse` 作为流水线最终步骤，整合权利要求分析、现有技术聚类、新颖性评分、AI 深度分析，自动生成 OA 答复辅助分析报告（5 部分结构化输出）
  Pipeline step 16: GenerateOaResponse — integrates claim analysis, prior art clusters, novelty scoring, AI deep analysis to generate structured OA response report

### 改进 / Improved
- **AI 对话流式响应支持 system_prompt** — `api_ai_chat` 和 `api_ai_chat_stream` 均支持传入自定义 system_prompt，可覆盖默认角色设定
  AI chat streaming now supports custom system_prompt override
- **流水线进度条更新** — 从 15 步同步更新为 16 步，前端进度显示适配新步骤
  Pipeline progress bar synced from 15 to 16 steps
- **PDF 专利文本提取增强** — `extract_pdf_text()` 新增 Rust 原生逐页提取（`extract_text_from_mem_by_pages`）作为第二级降级，在多栏中文专利排版下比标准模式效果更好。新增 `/api/patent/pdf/extract-text` 端点，返回按页分段的 JSON 数组，方便 AI 逐页分析。零新依赖
  PDF text extraction enhanced: added page-by-page extraction as 2nd fallback (better for multi-column Chinese patents); new `/api/patent/pdf/extract-text` endpoint returns per-page JSON array; zero new dependencies

---

## [v0.6.3] - 2026-06-22

### 新增 / Added
- **OA 一审结构化分析** — Prompt 重写，强制 AI 输出 5 部分固定结构：权利要求逐项解析 / 审查员驳回逻辑还原 / 特征对比总表 / 逐权利要求反驳论点 / 意见陈述书草稿。每项权利要求单独论述，引用对比文献具体段落
  OA first exam structured analysis: 5-part fixed output (claim breakdown / examiner logic / feature comparison table / counter-arguments / response draft)
- **分析结果分段展示** — 前端将 5 部分分析渲染为彩色卡片，特征对比表（绿色边框）突出显示，意见陈述书草稿可独立导出 `.txt` 直接粘贴提交
  Analysis result displayed in 5 color-coded cards; response draft exportable as `.txt`
- **深度模式增强** — `extract_oa_response_section` 辅助函数将 critique 审查范围缩小到第五部分意见陈述书，避免冗余分析
  Deep mode: critique now targets only the response draft section

### 改进 / Improved
- **OA 审查员自检增强** — `oa_critique` prompt 增加特征对比准确性检查维度，要求 AI 从审查员视角核实对比文献公开内容认定的准确性
  OA critique prompt enhanced with feature comparison accuracy verification
- **OA 分析 SSE 流式支持** — 新增 `send_chat_stream` 通用流式方法 + `office_action_response_stream` OA 流式端点 `/api/ai/office-action-response/stream`。前端实时显示文本生成过程，deep 模式两阶段流式（主分析 + 审查员自检），失败自动回退普通 POST
  SSE streaming support for OA analysis: real-time text display, two-phase streaming for deep mode (analysis + critique), automatic fallback to regular POST

### 修复 / Fixed
- **DOMPurify OA 页面遗漏** — `office_action_response.html` 仍使用 CDN 引用，导致断网时 JS 崩溃全黑。已替换为 `/static/purify.min.js`
  DOMPurify CDN → local in OA page (was missed in v0.6.2)
- **系统代理导致 API 连接失败** — Windows HTTP_PROXY 环境变量（`http://127.0.0.1:10808`）被 reqwest 库自动读取，拦截了 DeepSeek 请求。reqwest 客户端强制 `.no_proxy()` 绕过系统代理
  Windows system proxy (`HTTP_PROXY=127.0.0.1:10808`) blocked DeepSeek API calls; fixed with `.no_proxy()` on reqwest client
- **AI 请求超时 45s 过短** — `PROVIDER_HTTP_TIMEOUT_SECS` 从 45 秒提升至 180 秒，解决 DeepSeek v4-pro 推理模型处理长 prompt 超时问题
  HTTP timeout increased from 45s to 180s for reasoning model response times
- **start.bat 找不到 cargo** — `cargo` 不在 Windows 系统 PATH 中时编译失败。加入 `set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"`
  start.bat: added cargo to PATH for systems where it's not in Windows environment
- **start.bat 启动慢** — 每次运行都执行 `cargo build --release`（3-4分钟）。改为检测到已有二进制时跳过编译直达启动
  start.bat: skip build if release binary already exists (instant startup)
- **getRefs 重复推送** — `refs.push()` 对同一数据推送两次（`_uploadedData` + `uploadedData` Proxy），删除重复行
  Fixed duplicate refs.push() in getRefs function
- **dev.bat 同样缺少 cargo 路径** — 加入相同的 PATH 修复
  dev.bat: same cargo PATH fix

---

## [v0.6.2] - 2026-06-26

### 新增 / Added
- **搜索页 PDF 上传** — 搜索页新增 PDF 上传区，支持拖拽上传 + 点击选择，文件送至 `/api/upload/extract` 提取文本后结合搜索分析
  Search page PDF upload zone with drag-and-drop, text extraction via backend API
- **首页文件上传持久化** — 上传的文件信息通过 localStorage 持久化，页面刷新后自动恢复，不丢失文件引用
  Homepage file upload persistence: files survive page refresh via localStorage

### 改进 / Improved
- **DOMPurify 本地化** — 6 个模板（index/idea/ai/settings/patent_detail/oa-response）从 CDN 引用替换为 `/static/purify.min.js`，编译进二进制，完全消除网络依赖和断网黑屏
  DOMPurify localized: 6 templates use embedded `/static/purify.min.js`, no CDN dependency
- **启动脚本重构** — `start.bat` 重写为始终编译（删除旧二进制跳过逻辑），新增 `dev.bat` 调试模式快速启动脚本
  start.bat rewritten to always recompile; new dev.bat for debug-mode fast startup
- **代码质量加固** — 修复 3 个 clippy 警告（`manual_flatten` / `unnecessary_map_or` × 2），零警告通过
  3 clippy fixes: manual_flatten, 2x unnecessary_map_or → is_some_and
- **.gitignore 增强** — 增加 `.reasonix/` / 临时工具脚本 / 测试适配器 / 备份文件等保护规则
  .gitignore strengthened with entries for temp scripts, test adapters, backup files

### 修复 / Fixed
- **search.html CSS 重复** — 移除搜索页 PDF 上传区样式定义重复，修复多余 `</script>` 标签
  Fixed duplicate CSS definitions and extra `</script>` tag in search page

---

## [v0.6.1] - 2026-05-23

### 改进 / Improved
- **代码质量加固** — 消除生产路径 14 处 `unwrap()` 调用（`idea.rs` / `pages.rs` / `patent.rs` / `db/patent.rs` / `upload.rs`）
  Production code quality: eliminated 14 `unwrap()` calls across 5 source files
- **Pipeline 步骤同步** — 前端进度条从 14 步更新为 15 步（补齐 PriorArtCluster），子步骤显示从 AiDeepAnalysis 独享泛化为所有步骤通用
  Pipeline visualization: synced to 15 steps, sub-step progress generalized to all steps
- **聊天消息分段加载** — 后端 `GET /api/chat/:key` 支持 `?limit=N&offset=M` 分页，前端默认加载最近 50 条，提供"加载更多"按钮
  Chat pagination: backend paginated API + frontend load-more UI
- **文档治理** — STATUS.md / CLAUDE.md / docs/plans 版本同步，根目录冗余文件清理
  Documentation governance: STATUS.md, CLAUDE.md, plans synced to v0.6.1

### 修复 / Fixed
- **prior_art_cluster unwrap** — `best_cluster.unwrap().1` → `is_none_or()`（clippy 建议）
  prior_art_cluster unwrap eliminated via is_none_or
- **CI/CD release.yml** — 支持 `workflow_dispatch` 手动触发 + 按平台重命名二进制（解决 Linux/macOS 同名冲突）
  CI/CD: workflow_dispatch support + platform-specific binary naming

### 修复 / Fixed
- **Gitee Release 同步** — 补齐 v0.5.9 tag，创建 v0.5.10 / v0.6.0 Release 条目
  Gitee release sync: added missing v0.5.9 tag, created v0.5.10/v0.6.0 releases

---

## [v0.6.0] - 2026-05-23

### 新增 / Added
- **OA 答复分析页面** — 全新 `/oa-response` 独立页面，支持三种审查意见类型：一审/二审答复、非正常申请答辩、驳回后复审请求，各有专属 system prompt
  New OA Response page (`/oa-response`): supports 3 office action types — 1st/2nd OA, abnormal application, re-examination after rejection
- **三档分析深度** — OA 分析支持快速概览（单次简要）、标准分析（特征对比表+分层策略）、深度穷追（标准+AI 自检反驳，两次串行调用），用户按需选择
  Three-level analysis depth: Quick (single-pass brief), Standard (feature table + layered strategy), Deep (Standard + AI self-critique, two-pass serial)
- **AI 自检反驳机制** — 深度模式下 AI 先提答复方案，再换审查员视角逐条挑刺，输出「审查员视角预判」附在方案后
  AI self-critique: Deep mode generates response first, then re-analyzes from examiner's perspective, outputting "examiner's predicted objections"
- **特征对比表 + 分层策略** — 标准/深度模式下 AI 强制输出权利要求逐特征对比表，以及「否定技术启示→强调协同效果→保底修改」三层论证
  Feature comparison table + layered strategy: Standard/Deep modes output claim-by-claim feature comparison table and 3-tier argument structure
- **侧边栏导航 OA 入口** — 全局导航增加「OA答复」链接，方便快速访问
  Sidebar nav: added "OA Reply" link for quick access

### 改进 / Improved
- **AI 通俗表达规则** — 深度/中度模式新增第 8/7 条规则，要求 AI 保留全部技术分析能力但用通俗语言呈现结论和推理过程，避免堆砌公式
  Plain language rule added to deep/medium prompts: AI retains full analytical capability but explains conclusions in accessible language
- **代码质量加固** — 消除生产路径 10+ 处 `unwrap()` 调用（`idea.rs` / `pages.rs` / `patent.rs` / `db/patent.rs` / `upload.rs`），包括 `Response::builder().unwrap()` → match 模式、`text_result.unwrap()` → 统一 match、`country.unwrap()` → `country_val` 提前绑定、`unwrap_or_default()` 替代
  Production code quality: eliminated 10+ `unwrap()` calls across 5 source files, replaced with match/`unwrap_or_default()`/`expect()` patterns
- **文档同步** — STATUS.md 版本同步到 v0.6.0、CLAUDE.md Pipeline 步数修正为 15 步、v0.6.0 计划文档创建
  Documentation sync: STATUS.md updated to v0.6.0, CLAUDE.md pipeline step count corrected to 15, v0.6.0 plan doc created
- **仓库清理** — 删除根目录冗余 `main.rs`（过时副本）和 `write_start.py` 工具脚本，`.gitignore` 增加防护
  Repo cleanup: removed stale root `main.rs` and `write_start.py`, added .gitignore entries

### 修复 / Fixed
- **引用按钮不显示** — ai.html 的 getQuoteBtn 添加 document.body.contains 检测，修复 renderAllMessages 清空 DOM 后引用按钮丢失的问题
  Fixed quote button disappearing after renderAllMessages clears DOM — added document.body.contains check in getQuoteBtn
- **时间显示为中国时区** — idea.html 版本列表、侧边栏创意列表、对话消息三处时间从 UTC 改为 CST (UTC+8)，新增 toCST() 辅助函数
  Fixed timezone: idea page timestamps (version list, sidebar, chat messages) now display in CST (UTC+8) via new toCST() helper

### 新增 / Added
- **讨论深度选择器** — IDEA 创意讨论支持浅度/中度/深度三档，控制 AI 回答的分析深度和严谨程度
  Discussion depth selector: shallow/medium/deep modes for idea discussion, controls AI analysis depth
- **全站暂停按钮** — AI 助手、专利详情、创意讨论、方案对比四个页面统一增加 ■ 停止按钮，可中止 AI 回复后立即输入新话题
  Universal stop button: all 4 chat pages (AI Chat, Patent Detail, Idea Discussion, Compare) support AbortController-based stop
- **全站导出结论** — 所有对话页面统一支持将讨论历史导出为结构化结论（已定决策/达成的结论/待解决问题/风险项及等级）
  Universal export conclusions: all chat pages can export structured conclusions (decisions/conclusions/pending issues/risks)
- **通用导出结论 API** — 新增 `POST /api/ai/chat/conclusions`，支持 session_key 和 history 双源
  New API: POST /api/ai/chat/conclusions supporting session_key (DB) or history (in-memory) sources

### 改进 / Improved
- **深度模式 Prompt 重构** — AI 从「提问者」改为「深度回答者」，三档均不再向用户提问，改为控制回答深度
  Depth prompt refactored: AI changed from questioner to deep-answerer across all 3 modes
- **AI 超时提升至 300 秒** — 解决大上下文讨论超时问题
  AI timeout increased from 60s to 300s to handle large context discussions
- **Gemini CLI 误用修复** — 非 Gemini 服务商不再错误启用 Gemini CLI 模式
  Gemini CLI no longer applies to non-Gemini providers via is_gemini guard
- **启动日志增强** — 启动时输出 AI 服务商、模式、超时信息，便于排查
  Startup config log: prints AI provider, mode, timeout for easier debugging

### 修复 / Fixed
- **DeepSeek 模型名称修正** — 前端模型下拉列表移除无效的 deepseek-chat-v4-flash，仅保留有效模型
  Fixed DeepSeek model list: removed invalid model names, only deepseek-v4-flash and deepseek-v4-pro shown
- **设置页 Gemini CLI 联动** — 切换非 Gemini 服务商时自动禁用 Gemini CLI 开关
  Settings page: auto-disables Gemini CLI toggle when switching away from Gemini provider

### 技术 / Technical
- **新增自动化测试** — 3 个测试覆盖 Gemini CLI 模式保护和超时配置（共 121 测试通过）
  3 automated tests for Gemini CLI guard and timeout config (121 total tests passing)

## [v0.5.9] - 2026-05-14

### 新增 / Added
- **设置页 AI 服务商预设** — 支持 DeepSeek / 小米 MiMo / 商汤 SenseNova / OpenRouter / Google Gemini 一键切换，模型下拉随服务商动态变化
  Settings page: AI provider presets (DeepSeek/Xiaomi/SenseTime/OpenRouter/Gemini) with dynamic model dropdowns
- **聊天图片粘贴支持** — AI 助手页面支持 Ctrl+V 粘贴图片，基于 Gemini 等多模态模型识别图片内容
  AI Chat: paste image support (Ctrl+V), uses multimodal models (Gemini) for image recognition
- **专家模型配置（深度分析）** — 设置页新增"专家模型"下拉框，独立于默认模型，用于创造性分析、侵权评估等高推理任务
  Expert model config: separate dropdown for deep analysis tasks (inventiveness, infringement, claims, office action)
- **SerpAPI 余额/用量显示** — 设置页新增 SerpAPI 余额进度条，显示 plan_name、searches_per_month、当月用量、剩余次数
  Settings page: SerpAPI balance indicator with progress bar (plan, quota, usage, remaining)
- **对话跨设备同步** — AI 助手和专利详情页的聊天记录从 localStorage 迁移到后端 SQLite 持久化，换设备不丢失
  Cross-device chat sync: chat history migrated from localStorage to backend SQLite persistence
- **聊天记录 CRUD API** — 新增 `GET/POST /api/chat/:key` 和 `POST /api/chat/:key/delete` 三个端点
  Chat records CRUD API: 3 new endpoints for get/save/delete chat messages
- **CI/CD 自动化** — GitHub Actions: push/PR 到 main 自动运行 fmt + clippy + test；打 v* tag 自动构建全平台 Release
  CI/CD: GitHub Actions CI (fmt + clippy + test) and Release (build for ubuntu/windows/macos, publish)

### 改进 / Improved
- **AI 专家深度增强** — 4 个深度分析端点（创造性三步法分析、权利要求分析、侵权评估、审查意见答复）自动使用专家模型（默认 deepseek-reasoner），提升分析质量；inventiveness_analysis 提示词增加结构化输出（结论/置信度/证据/反论/下一步）
  AI expert enhancement: 4 deep analysis endpoints now use expert model (default deepseek-reasoner); inventiveness prompt enhanced with structured output (conclusion/confidence/evidence/counterargument/next-step)
- **分析页面模型标识** — 创造性分析、一审答复、权利要求分析、侵权评估按钮添加 (Reasoner) 标签，明确标识使用深度推理模型
  Analysis page model badges: (Reasoner) label added to inventiveness, OA, claims analysis, and risk assessment buttons
- **SerpAPI 中文搜索精度** — 中文查询自动附加 `hl=zh-cn&gl=cn&lr=lang_zh-CN` 参数，提升中文专利搜索命中率
  SerpAPI Chinese search accuracy: auto-attach hl/gl/lr params for Chinese queries
- **本地 FTS5 排序权重** — BM25 权重调优：标题 10.0、专利号 5.0、摘要 5.0、权利要求 3.0、申请人 2.0、发明人 2.0、IPC 1.0
  FTS5 BM25 ranking weights tuned: title 10.0, patent_number 5.0, abstract 5.0, claims 3.0, applicant 2.0, inventor 2.0, IPC 1.0
- **数据库 schema 升级到 v13** — 新增 `chat_records` 表用于聊天记录持久化
  Database schema upgraded to v13 (chat_records table)
- **聊天输入框升级** — input 替换为 textarea，支持 Shift+Enter 换行、Enter 发送，支持图片粘贴预览
  Chat input upgraded to textarea with Shift+Enter for newlines, Enter to send, image paste preview

### 修复 / Fixed
- **Gemini API 双斜杠 URL 导致 404** — AI client URL 拼接时 trim 尾斜杠，修复 Gemini base_url 尾部 `/` 导致 `openai//chat/completions` 404 问题
  Fixed Gemini API 404 due to double-slash URL (trailing slash in base_url)
- **Gemini 模型配额选择** — 默认模型从 gemini-2.0-flash（免费配额耗尽）改为 gemini-2.5-flash（有可用配额）
  Default Gemini model changed from gemini-2.0-flash (quota=0) to gemini-2.5-flash (working)

### 测试 / Tests
- **聊天记录集成测试** — 新增 6 个测试覆盖 chat CRUD、会话隔离、边界条件
  6 new chat record integration tests (CRUD, isolation, edge cases)
- **Schema 版本断言更新** — 3 个集成测试中的版本断言从 12 更新为 13
  3 integration tests updated schema version assertion from 12 to 13

---

## [v0.5.8] - 2026-05-11

### 新增 / Added
- **SerpAPI 多 Key 轮询** -- 支持配置最多 5 个 SerpAPI Key 自动轮询，突破单账号每月 250 次限制
  SerpAPI multi-key round-robin -- supports up to 5 keys to bypass monthly 250-query limit
- **设置页多 Key UI** -- 设置页面支持动态增删 SerpAPI Key 行
  Settings page multi-key UI with dynamic add/delete rows
- **AI 对话持久化** — AI 助手页 (`/ai`) 和专利详情页 (`/patent/:id`) 的聊天记录通过 localStorage 持久化保存，页面刷新后自动恢复
  AI chat persistence via localStorage for AI Assistant and Patent Detail pages (survives page refresh)
- **网络错误重试按钮** — 三个 AI 对话页面（AI 助手 / 专利详情 / 创意推演）在网络错误时显示 🔄 重试按钮，一键重发上一条消息，无需手动复制
  Retry button on network errors for all 3 AI chat pages, one-click resend of last message

### 改进 / Improved
- **搜索源精简** — 仅保留 SerpAPI + 本地数据库，移除 Firecrawl/Bing/Lens.org/CNIPR/搜狗，代码减少约 1100 行
  Search sources simplified to SerpAPI + local DB only (removed Firecrawl/Bing/Lens.org/CNIPR/Sogou, ~1100 lines removed)
- **AI 服务商精简** — 仅保留 DeepSeek，移除 6 个备用 AI 服务商（智谱/OpenRouter/Gemini/OpenAI/NVIDIA/Ollama）
  AI providers simplified to DeepSeek only (removed 6 fallback providers)
- **设置页 UI 简化** — 只显示 SerpAPI 多 Key 管理和 DeepSeek 配置，删除已移除服务的配置项
  Settings page UI simplified to show only SerpAPI + DeepSeek configuration
- **`.claude/settings.local.json` 权限配置修正** — 删除无效的 `allowMode` 键，按官方文档使用 `defaultMode: "bypassPermissions"`
  Fixed Claude Code permissions config: removed invalid `allowMode` key, uses official `defaultMode: "bypassPermissions"`

### 修复 / Fixed
- 设置页删除 Key 行后保存丢失数据（`querySelectorAll` 修复）
  Fixed key loss after deleting a row on settings page (querySelectorAll fix)
- AI 备用服务商自动启用 bug（`ai_client()` 回退到主 AI 优先）
  Fixed auto-promotion of backup AI providers (ai_client() now prefers primary)
- 生产路径 `unwrap()` 消除（search.rs 等）
  Removed unwrap() from production code paths (search.rs, etc.)
- `api_patent_pdf` Handler 编译错误（内联方法链拆解）
  Fixed api_patent_pdf Handler trait compilation error

### 移除 / Removed
- 搜索源：Firecrawl / Bing / Lens.org / CNIPR / 搜狗（已移除全部代码）
- AI 服务商：智谱 GLM / OpenRouter / Gemini / OpenAI / NVIDIA / Ollama（仅保留 DeepSeek）
- 配置项：`bing_api_key` / `lens_api_key` / `firecrawl_api_key` / `cnipr_*` / `ai_fallbacks`

---

## [v0.5.7] - 2026-05-02

### 新增 / Added
- **Firecrawl 专利兜底搜索** -- 新增 Firecrawl 作为 SerpAPI 超时/无结果时的降级源
  Added Firecrawl patent fallback search when SerpAPI times out or returns no results

### 改进 / Improved
- 启动与搜索质量优化
  Startup and search quality improvements

---

## [v0.5.6] - 2026-04-18

### 新增 / Added
- **研发状态机持久化（ResearchState Persistence）** -- 新增 `idea_research_state` 表，研发假设/排除路径/开放问题/已验证结论可独立持久化并跨续跑保留
  Added persistent `idea_research_state` table for hypothesis/excluded paths/open questions/verified claims across runs
- **ResearchState API** -- 新增读取与更新接口（`GET/POST /api/idea/:id/research-state`）
  Added read/update API for research state (`GET/POST /api/idea/:id/research-state`)
- **中途重定向重跑（Redirect Run）** -- 新增 `POST /api/idea/:id/redirect`，支持注入新约束并从指定步骤跳转重跑
  Added redirect endpoint to inject constraints and restart from a specified step (`POST /api/idea/:id/redirect`)

### 改进 / Improved
- Orchestrator 每步成功后自动落盘 `ResearchState`，删除创意时级联清理对应研发状态
  Orchestrator now persists research state after each successful step and cleans it up on idea deletion
- 数据库 schema 升级到 v12，并补齐集成测试覆盖 `research_state` CRUD
  Database schema upgraded to v12 with integration coverage for `research_state` CRUD

---

## [v0.5.4] - 2026-04-18

### 新增 / Added
- **移动端 C ABI 启动入口** -- 主仓新增/补齐 innoforge_start_server + patent_hub_start_server 兼容别名
  Mobile C ABI startup entry -- main repo adds/completes innoforge_start_server + patent_hub_start_server compatible aliases
- **Desktop 壳入口对齐** -- 窗口入口改为本地 http://127.0.0.1:3000，核心品牌字段对齐
  Desktop shell entry alignment -- window entry changed to local http://127.0.0.1:3000, core brand fields aligned
- **iOS 壳对齐** -- 改用 innoforge.db 与 innoforge_start_server，Bundle Identifier/显示名对齐
  iOS shell alignment -- switched to innoforge.db and innoforge_start_server, Bundle ID/display name aligned
- **Harmony 品牌对齐** -- app 元数据与页面文案品牌版本对齐至 0.5.4
  Harmony brand alignment -- app metadata and page text brand version aligned to 0.5.4

---

## [v0.4.4] - 2026-04-03

### 新增 / Added
- **多维深度推演引擎** -- AI 深度分析升级为 7 轮多维推演（科学推导/辩证批判/知识审计/本质还原/减法思维/跨域映射 + 跨维度合成）
  Multi-dimensional deep reasoning engine -- 7-round analysis (scientific deduction / dialectical critique / knowledge audit / essence reduction / subtractive thinking / cross-domain mapping + synthesis)

### 修复 / Fixed
- 侵权评估结果字段名修正（assessment → analysis，前端可正确显示）
  Risk assessment field name fix (assessment → analysis)
- 创意删除级联清理特征卡片（FK constraint 修复）
  Idea deletion cascades to feature cards (FK constraint fix)
- 13 步文案全面修正（模板 + 注释中残留的 "12 步" 全部更新）
  All "12-step" text updated to "13-step" across templates and comments
- 设置页备用 AI 表单 XSS 加固（innerHTML → createElement）
  Settings page fallback AI form XSS hardening
- gitignore 清理（忽略临时测试文件）
  gitignore cleanup for temp test files

---

## [v0.4.3] - 2026-04-02

### 新增 / Added
- **Pipeline 13 步** -- 新增 PriorArtCluster 步骤（现有技术按主题聚类），优化矛盾检测上游数据
  Pipeline upgraded to 13 steps -- PriorArtCluster groups similar prior art by topic
- **特征卡片系统** -- Feature Card CRUD + 差异对比 API（`/api/ideas/:id/feature-cards`, `/api/feature-cards/diff`）
  Feature Cards system -- CRUD + diff comparison API for structured idea features
- **AI 流式聊天** -- SSE 方式逐字返回 AI 回答（`/api/ai/chat/stream`）
  AI streaming chat -- SSE-based token-by-token response
- **Pipeline 断点续跑** -- 中断后可从快照恢复（`/api/idea/:id/resume`）
  Pipeline resume -- restore from snapshot after interruption
- **HTML 验证报告** -- 可视化验证结果页面（`/api/idea/:id/report.html`）
  HTML validation report -- visual report page
- **批量创意对比** -- 2-10 个创意同时对比（`/api/ideas/batch-compare`）
  Batch idea comparison -- compare 2-10 ideas simultaneously
- **CORS 中间件** -- 支持跨域 API 调用（MCP 客户端等）
  CORS middleware -- enables cross-origin API calls for MCP clients

### 安全修复 / Security Fixes
- **XSS 防护** -- 全部 5 个 HTML 模板加入 DOMPurify，innerHTML 改为 createElement + textContent
  XSS protection -- DOMPurify added to all 5 HTML templates, innerHTML replaced with safe DOM APIs
- **SSRF 防护** -- 图片代理添加域名白名单（仅允许 googleapis.com / espacenet.com / sogou.com）
  SSRF protection -- image proxy now validates URL against domain allowlist
- **AI 全局超时** -- 从 24 分钟最坏情况降为 60 秒全局上限
  AI global timeout -- worst case reduced from 24 min to 60s global cap

### 改进 / Improved
- Pipeline 通道自动清理（超 5 分钟自动移除，防止内存泄漏）
  Pipeline channel auto-cleanup (removes stale entries after 5 min)
- 数据库 schema 升级到 v6（新增 feature_cards 表）
  Database schema upgraded to v6 (feature_cards table)
- Skill Router 安全规则：允许代码审查类任务讨论漏洞
  Skill Router security: allow code review tasks that discuss vulnerabilities

---

## [v0.4.2] - 2026-03-30

### 新增 / Added
- **历史记录增强** -- 显示精确时间（HH:MM）而非仅日期，同一天多条记录可清晰区分
  History records enhancement -- show precise time (HH:MM), clearly distinguish same-day entries
- **内容摘要预览** -- 历史列表显示创意描述前 40 字，快速识别每条记录
  Description preview -- show first 40 chars in history list for quick identification
- **对话计数标识** -- 显示每条创意的对话消息数，一目了然
  Chat count indicator -- show conversation message count per idea
- **自动滚动** -- 点击历史记录后自动滚动到对话区域
  Auto-scroll to discussion panel when clicking history items

### 改进 / Improved
- IdeaSummary 增加 description 和 message_count 字段
  IdeaSummary includes description and message_count fields
- list_ideas 查询优化，子查询统计消息数
  list_ideas query optimized with subquery for message count

---

## [v0.4.1] - 2026-03-30

### 新增 / Added
- **首页重塑** -- 从搜索框改为研发助手入口，三种模式（AI 对话 / 快速验证 / 深度验证）
  Homepage redesign -- from search box to R&D assistant entry with 3 modes
- **AI 对话增强** -- 专家级 prompt + 思维框架（第一性原理 / TRIZ / 逆向工程）
  AI conversation enhancement -- expert-level prompt with thinking frameworks
- **智能上下文管理** -- 超 8 轮自动压缩 + 摘要长记忆
  Smart context management -- auto-compress after 8 rounds + summary long memory
- **历史记录管理** -- 支持删除创意记录（级联清理对话）
  History management -- delete ideas with cascading message cleanup
- **文件上传** -- 首页拖拽上传 + 聊天区 📎 附件按钮（PDF/Word/图片）
  File upload -- drag & drop on homepage + chat attachment button

### 修复 / Fixed
- 评分显示精度（97.19... → 97.2）/ Score display precision fix
- AI 设置回显（不再重置为默认智谱）/ AI settings dropdown reflects saved value
- SerpAPI 免费额度（100 → 250 次/月）/ SerpAPI free quota corrected
- BAT 启动脚本中文编码 / BAT script Chinese encoding fix
- 讨论总结错误改为友好内联提示 / Discussion summary error as inline message

---

## [v0.4.0] - 2026-03-30

### 重大变更 / Breaking Changes
- **Pipeline 统一** -- api_idea_analyze 改为 pipeline 快捷模式，删除 220 行重复代码
  Pipeline unification -- api_idea_analyze uses quick_mode wrapper, removed 220 lines of duplicate code
- **仓库架构重组** -- 主仓瘦身为纯 Rust 核心，iOS/鸿蒙/Tauri 拆至独立仓库
  Repository restructuring -- core repo is pure Rust, iOS/HarmonyOS/Tauri split to independent repos

### 新增 / Added
- PipelineRunner 支持 quick_mode，跳过非必要步骤加速验证
  PipelineRunner supports quick_mode, skipping non-essential steps
- 前端「快速验证」（6 步）/ 「深度验证」（12 步）切换
  Frontend quick validation (6 steps) / deep validation (12 steps) toggle
- Android 固定签名证书，后续更新可直接覆盖安装
  Android fixed signing certificate for seamless updates
- CHANGELOG.md + CONTRIBUTING.md / Changelog and contributing guide

### 改进 / Improved
- cargo fmt 全量格式化 + cargo clippy 零警告 / Full formatting + zero clippy warnings
- .gitattributes 优化 GitHub 语言统计（Rust 占比 90%+）/ GitHub language stats optimized
- 清理冗余文件（Node.js 依赖、过时 CI、构建产物）/ Cleanup redundant files

---

## [v0.3.5] - 2026-03-29

### 新增 / Added
- 搜狗搜索内置免费方案，零配置开箱即用（国内无需 VPN 无需 Key）
  Built-in Sogou search, zero-config for China (no VPN, no API key needed)
- Bing Web Search API 支持（国内可用）/ Bing Web Search API support
- Lens.org 专利搜索 API 支持 / Lens.org patent search API support
- 搜索降级链：SerpAPI → Google Patents → Bing → Lens.org → 搜狗 → 本地 DB
  Search degradation chain: SerpAPI → Google Patents → Bing → Lens.org → Sogou → Local DB
- 设置页面新增「国内搜索配置」区域 / Settings page: domestic search configuration section
- 使用免费搜索时自动提示升级 / Auto-prompt to upgrade when using free search

---

## [v0.3.4] - 2026-03-29

### 修复 / Fixed
- APP 端创意分析 AI 失败时降级评分 / Fallback scoring when AI analysis fails on APP
- Tauri 前端浏览器测试路由 / Tauri frontend browser test routing
- 文档上传支持 .docx + GBK 编码处理 / Document upload: .docx support + GBK encoding
- AI 错误提示改善 / Improved AI error messages
- Pipeline SSE 时序修复 / Pipeline SSE timing fix
- 空 query 搜索校验 + 收藏专利 ID 验证 / Empty query validation + favorite patent ID check
- 收藏标签前端 UI 优化 / Favorites tag UI polish

---

## [v0.3.3] - 2026-03-27

### 新增 / Added
- 12 步创新验证流水线（ParseInput → ScoreNovelty → AI 分析 → 报告生成）
  12-step innovation validation pipeline
- 设置持久化（SQLite 存储，重启不丢失）/ Settings persistence in SQLite
- 鸿蒙 APP 构建配置 / HarmonyOS APP build configuration
- 多平台 APP 支持框架 / Multi-platform APP framework
- 全面中文化 / Full Chinese localization

### 修复 / Fixed
- 测试断言修复 / Test assertion fixes
- 引用准确性提升 / Citation accuracy improvements
- i18n 补全 / i18n completeness
- Clippy 错误修复 / Clippy error fixes

---

## [v0.3.2] - 2026-03-26

### 新增 / Added
- 设置页面改造：多 AI 预设 + 注册引导 + 自定义支持
  Settings page redesign: multi-AI presets + registration guide + custom support
- 纯 Rust Android APP 方案（无 Java 依赖）
  Pure Rust Android APP (no Java dependency)

### 修复 / Fixed
- 设置保存优化（先更新内存，.env 写入可选）/ Settings save optimization
- AI 未配置时友好中文提示 / Friendly Chinese prompt when AI not configured
- Android APK cdylib 共享库替代可执行文件 / Android APK: cdylib shared library
- wry 0.46 API 变更适配 / wry 0.46 API changes adaptation

---

## [v0.3.1] - 2026-03-26

### 新增 / Added
- Android APP 支持（ARM64 + x86_64 双架构）
  Android APP support (ARM64 + x86_64 dual architecture)
- Dioxus Mobile 移动端方案 / Dioxus Mobile solution
- 纯 Java WebView 方案（最终采用）/ Pure Java WebView approach (final choice)

### 修复 / Fixed
- APK 签名路径和上传条件 / APK signing path and upload conditions
- Android APP 闪退和图标问题 / Android APP crash and icon issues
- 静态文件内嵌二进制（Android 兼容）/ Static files embedded in binary
- Android 9+ 允许 localhost 明文 HTTP / Android 9+ cleartext HTTP for localhost
- CI 构建流程优化 / CI build workflow optimization

---

## [v0.3.0] - 2026-03-25

### 新增 / Added
- IPC 分类浏览 API / IPC classification browsing API
- 混合相关性评分算法（TF-IDF + 位置加权）/ Hybrid relevance scoring (TF-IDF + position weighting)
- Chart.js 可视化统计图表 / Chart.js visualization and statistics
- 对比矩阵 + 侵权风险评估 UI / Comparison matrix + infringement risk assessment UI
- 权利要求分析 + 批量摘要 / Claims analysis + batch summarize
- PWA 支持（可安装为桌面/移动应用）/ PWA support (installable as app)
- MCP Server（AI Agent 集成）/ MCP Server for AI Agent integration

---

## [v0.2.0] - 2026-03-24

### 新增 / Added
- AI 多服务商自动容灾切换（智谱 GLM、OpenRouter、Gemini、OpenAI、NVIDIA、DeepSeek）
  AI multi-provider automatic failover (6 providers)
- 专利技术附图查看 + 本地图片代理 / Patent drawings viewer + local image proxy
- PDF 导出（含附图）/ PDF export with drawings
- 中英双语国际化（i18n）/ Bilingual internationalization
- 搜索结果智能去重 / Smart search result deduplication

---

## [v0.1.0] - 2026-02-24

### 新增 / Added
- 在线专利搜索（SerpAPI + Google Patents）/ Online patent search
- 本地 SQLite 数据库 + FTS5 全文搜索 / Local SQLite + FTS5 full-text search
- AI 智能分析（OpenAI 兼容 API）/ AI analysis (OpenAI compatible API)
- 专利对比分析 / Patent comparison analysis
- 相似专利推荐 / Similar patent recommendations
- 文件上传对比 / File upload comparison
- 搜索历史管理 / Search history management
- 统计图表展示 / Statistics charts
- Excel 数据导出 / Excel data export
- 跨平台支持（Windows/Linux/macOS）/ Cross-platform support
- 设置页面（网页配置 API Key）/ Settings page (web-based API key configuration)
