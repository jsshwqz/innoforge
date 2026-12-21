# API 文档 / API Documentation

## 基础 URL / Base URL

```
http://127.0.0.1:3000
```

> 默认端口为 `3000`，可通过环境变量 `INNOFORGE_PORT` 覆盖。

## 说明 / Notes

- **完整端点清单**见 [`API-ROUTES.md`](API-ROUTES.md)（自动生成，含方法 / 路径 / 处理函数 / 源码行）；**逐端点的字段级契约**（路径参数、请求体字段、响应顶层键）见 [`API-CONTRACTS.md`](API-CONTRACTS.md)。本文只写语义、示例与使用注意事项。
- 搜索历史为前端 `localStorage`，没有 `/api/search/history` 接口。
- 详情页是页面路由 `GET /patent/:id`，不是 JSON API。
- AI 分析相关接口均为 OpenAI 兼容下游能力封装。
- 全局请求超时：300 秒（防止大上下文提前超时）。
- SSE（Server-Sent Events）端点使用标准 `text/event-stream` 格式。

---

## 页面路由 / Page Routes

| Method | Path | Description |
|---|---|---|
| GET | `/` | 首页 / Home |
| GET | `/search` | 搜索页 / Search page |
| GET | `/compare` | 专利对比页 / Patent comparison page |
| GET | `/ai` | AI 助手页 / AI assistant page |
| GET | `/settings` | 设置页 / Settings page |
| GET | `/patent/:id` | 专利详情页 / Patent detail page |
| GET | `/idea` | 创意验证页 / Idea validation page |
| GET | `/oa-response` | 审查意见答复页 / Office action response page |
| GET | `/static/*path` | 内嵌静态资源 / Embedded static assets |

> 注：`/test`（调试页）与 `/import`（样例导入页）两条页面路由已在代码中移除，故不再列出（issue #62）。

---

## 搜索接口 / Search APIs

### 1) 本地搜索 / Local Search

**POST** `/api/search`

Request:

```json
{
  "query": "人工智能",
  "page": 1,
  "page_size": 20,
  "country": "CN",
  "date_from": "2020-01-01",
  "date_to": "2024-12-31",
  "search_type": "inventor",
  "sort_by": "relevance"
}
```

Fields:
- `query` (required)
- `page` (optional, default `1`)
- `page_size` (optional, default `20`)
- `country` (optional)
- `date_from`, `date_to` (optional, `YYYY-MM-DD`)
- `search_type` (optional): `applicant | inventor | patent_number | keyword`
- `sort_by` (optional): `relevance | new | old`

Response:

```json
{
  "patents": [
    {
      "id": "uuid",
      "patent_number": "CN1234567A",
      "title": "示例标题",
      "abstract_text": "摘要...",
      "applicant": "示例申请人",
      "inventor": "示例发明人",
      "filing_date": "2024-01-01",
      "country": "CN",
      "relevance_score": 92.5,
      "score_source": "发明人包含匹配"
    }
  ],
  "total": 123,
  "page": 1,
  "page_size": 20,
  "search_type": "inventor",
  "matched_fields": ["inventor"],
  "applied_filter": "inventor_only",
  "dedup_removed": 0
}
```

**多词语义（issue #72）**: 当 `query` 含空格分出多个 token 时，本地搜索走 **OR 语义**——
每个 token 命中 `title / abstract_text / applicant / inventor / patent_number` 任一字段即返回该行。
单 token 时行为与旧整串 `%query%` LIKE 一致。

**排序规则（issue #85）**: 多词检索按**命中 token 数**降序排列——每 token 命中上述 5 个字段
中任一个即计 1 分，总命中数高者排前。同分时按 `filing_date DESC` 兜底。排序在 SQL 内完成
（`ORDER BY ... LIMIT/OFFSET`），保证跨页全局有序，非页内重排。
**核心不变量**：`ORDER BY` 计数用的列集合与 `WHERE` 的 OR LIKE 列集合**逐字相同**
（共用同一 `FIELDS` 常量），杜绝「结果集里有它、排序数不到它」的口径分裂。
`relevance_score` 字段由 `calculate_mixed_relevance` 独立计算（含姓名/标题/bigram 等加权），
与排序用的命中计数同向但不完全等价——命中数决定粗序，`relevance_score` 供展示参考。

**自证字段（issue #72）**:
- `matched_fields`: 本次实际查询的数据库字段列表（如 `["inventor"]` 或 `["title","abstract_text","applicant","inventor","patent_number"]`）。
- `applied_filter`: 检索策略标识：`inventor_only` / `applicant_only` / `patent_number` / `single_token_like` / `multi_token_or`。
- `reason`（仅 0 命中出现）: 解释为何无结果，如 `"查询被判定为发明人检索，但发明人列无匹配"` / `"多词 OR 检索：库中无任一 token 命中"` / `"库中无匹配该词的专利"`。

### 2) 在线搜索 / Online Search

**POST** `/api/search/online`

Request 与 `/api/search` 相同。优先走 SerpAPI（多 Key 轮询），失败自动回落本地搜索。

Response（SerpAPI 命中）:

```json
{
  "patents": [],
  "total": 0,
  "page": 1,
  "page_size": 10,
  "source": "serpapi"
}
```

Response（本地回落）:

```json
{
  "patents": [],
  "total": 0,
  "page": 1,
  "page_size": 20,
  "source": "local"
}
```

### 3) 统计 / Stats

**POST** `/api/search/stats`

Request 与 `/api/search` 相同（用于保持筛选一致）。

Response:

```json
{
  "total": 100,
  "applicants": [["公司A", 20], ["公司B", 15]],
  "countries": [["CN", 50], ["US", 30]],
  "years": [["2020", 10], ["2021", 20]]
}
```

### 4) 导出 CSV / Export CSV

**POST** `/api/search/export`

Request 与 `/api/search` 相同，返回 `text/csv` 文件流。

### 5) AI 分析搜索结果 / AI Analyze Search Results

**POST** `/api/search/analyze`

Request:

```json
{
  "query": "机器视觉",
  "patents": [
    { "title": "A", "abstract_text": "..." },
    { "title": "B", "abstract_text": "..." }
  ]
}
```

Response:

```json
{
  "status": "ok",
  "analysis": {}
}
```

---

## 专利接口 / Patent APIs

### 1) 按专利号抓取 / Fetch Patent by Number

**POST** `/api/patent/fetch`

Request:

```json
{
  "patent_number": "EP1234567",
  "source": "epo"
}
```

`source`: `epo | uspto`（默认 `epo`）

### 2) 批量导入 / Import Patents

**POST** `/api/patents/import`

Request:

```json
{
  "patents": []
}
```

> 推荐配合 `tools/import_public_patents.py` 使用，可将公开公告数据包（CSV/JSON/JSONL）批量导入本地库。

### 3) 丰富专利信息 / Enrich Patent

**GET** `/api/patent/enrich/:id`

**GET** `/api/patent/enrich-free/:id`

### 3.1) 从专利 PDF 文档提取真实单张附图 / Extract Real Drawings from Patent PDF

**POST** `/api/patent/:id/extract-pdf-drawings`

从专利关联的官方 PDF（`pdf_url`）中提取真实单张附图（Image XObjects 或 `说明书附图` 专属页），过滤条形码、印章与纯文字页，更新 `patent.images` 并返回提取出的附图 Data URL 列表。

Response:

```json
{
  "status": "ok",
  "count": 5,
  "images": ["data:image/jpeg;base64,..."],
  "pdf_url": "https://patentimages.storage.googleapis.com/..."
}
```

### 4) 相似专利推荐 / Similar Patents

**GET** `/api/patent/similar/:id`

### 5) 上传文档对比 / Upload Compare

**POST** `/api/upload/compare` (`multipart/form-data`)

Fields:
- `file` (`.txt` 等文本文件)
- `patent_id`

> 文件类型以**内容魔数**为准，不以文件名为准（issue #97）：命中 `%PDF-` 判 PDF、命中 `PK\x03\x04` 判 DOCX，二者都覆盖文件名给出的扩展名；魔数不命中才回退扩展名。`/api/upload/extract` 同规则。
> 文件名取不到时（部分客户端对非 ASCII 名只发 `filename*=UTF-8''…` 而不发 `filename=`）会回落到 `unknown.txt`，此时扩展名不可信——正因如此判型必须靠魔数。
> 报错文案对应真实原因：内容既非 PDF/DOCX、又不能按 UTF-8/GBK 解出文本时，返回 `无法识别文件类型，请上传 PDF、DOCX、TXT 或图片文件`，不再误报"文件编码不支持"。

---

## AI 接口 / AI APIs

### 1) 对话 / Chat

**POST** `/api/ai/chat`

```json
{
  "message": "请分析该专利创新点",
  "patent_id": "uuid-optional"
}
```

### 2) 流式对话 / Chat Stream (SSE)

**POST** `/api/ai/chat/stream`

与 `/api/ai/chat` 相同的请求体，返回 `text/event-stream` 流式响应。

### 3) 对话结论 / Chat Conclusions

**POST** `/api/ai/chat/conclusions`

```json
{
  "message": "请分析该专利创新点",
  "patent_id": "uuid-optional"
}
```

返回 AI 对话的关键结论摘要。

### 4) 摘要 / Summarize

**POST** `/api/ai/summarize`

```json
{
  "patent_number": "CN1234567A"
}
```

### 5) 对比 / Compare

**POST** `/api/ai/compare`

```json
{
  "patent_id1": "uuid-or-number-1",
  "patent_id2": "uuid-or-number-2"
}
```

### 6) 威胁评估 / Threat Assessment

**POST** `/api/ai/threat-assessment`

```json
{
  "patent_id": "uuid",
  "query": "评估该专利对本创意的威胁"
}
```

### 7) 权利要求图表 / Claim Chart

**POST** `/api/ai/claim-chart`

```json
{
  "patent_id": "uuid",
  "idea_id": "uuid"
}
```

### 8) 多专利对比矩阵 / Compare Matrix

**POST** `/api/ai/compare-matrix`

```json
{
  "patent_ids": ["uuid-1", "uuid-2", "uuid-3"]
}
```

---

## 创意验证 / Idea Validation & Pipeline APIs

> 创研台核心功能：16 步创新验证管道，支持断点续跑、状态机编排、SSE 进度推送。

### 1) 提交创意 / Submit Idea

**POST** `/api/idea/submit`

Request (`IdeaSubmitRequest`):

```json
{
  "title": "基于深度学习的图像识别方法",
  "description": "本发明涉及一种...",
  "technical_domain": "人工智能",
  "industry_field": "信息技术"
}
```

Response:

```json
{
  "status": "ok",
  "idea_id": "uuid"
}
```

### 2) 快速分析 / Quick Analyze

**POST** `/api/idea/analyze`

```json
{
  "idea_id": "uuid"
}
```

### 3) 启动管道 / Start Pipeline

**POST** `/api/idea/pipeline`

启动完整 16 步验证管道（搜索 → 解析 → 相似度 → 矛盾检测 → 深度推理 → 综合报告）。

```json
{
  "idea_id": "uuid"
}
```

Response:

```json
{
  "status": "ok",
  "idea_id": "uuid",
  "message": "管道已启动，请通过 SSE 监听进度"
}
```

### 4) 断点续跑 / Resume Pipeline

**POST** `/api/idea/:id/resume`

从上一次失败或中断的步骤继续执行管道。

Response:

```json
{
  "status": "ok",
  "idea_id": "uuid",
  "resumed_from_step": "StepX"
}
```

### 5) SSE 进度流 / Pipeline Progress (SSE)

**GET** `/api/idea/:id/progress`

返回 `text/event-stream`，推送管道执行进度。每条事件包含当前步骤名称、完成百分比、中间结果。

### 6) 获取创意详情 / Get Idea

**GET** `/api/idea/:id`

### 7) 列出所有创意 / List Ideas

**GET** `/api/idea/list`

### 8) 删除创意 / Delete Idea

**POST** `/api/idea/:id/delete`

级联删除：创意 + 消息 + 特征卡片 + 管道快照 + 证据链。

### 9) 证据链 / Evidence Chain

**GET** `/api/idea/:id/evidence`

返回管道执行过程中积累的全部证据条目。

### 10) 创意对话 / Idea Multi-Round Chat

**POST** `/api/idea/:id/chat`

```json
{
  "message": "这个创意的差异化优势在哪里？"
}
```

### 11) 获取对话消息 / Get Idea Messages

**GET** `/api/idea/:id/messages`

### 12) 对话结论 / Chat Conclusions

**GET** `/api/idea/:id/chat/conclusions`

### 13) 总结讨论 / Summarize Discussion

**POST** `/api/idea/:id/summarize`

### 14) 验证报告 / Report

**GET** `/api/idea/:id/report?type=executive`

Query 参数 `type`: `executive | technical | patent | bom_pack | journal_draft | full`（v0.9.69 新增 `patent` 专利代理师实战版报告，含 D1/D2 Claim Chart、三步法映射表、权要攻防树、未来 3~5 年替代实施例布局与第 26.4/22.3 条自检表）。

**POST** `/api/idea/decompose`

v0.7.0 研发问题结构化四元组拆解器（v0.9.69）：请求体 `{"title": "...", "description": "...", "use_ai": true}`，将模糊想法拆解为「技术对象 + 量化目标效果 + 工程边界约束 + 核心矛盾对 + 推荐检索词」（支持快模型通道与零联网确定性兜底）。

返回 JSON 格式的验证报告。

### 15) HTML 报告 / Report HTML

**GET** `/api/idea/:id/report.html`

返回可直接渲染的 HTML 报告。

### 16) 研发状态 / Research State

**GET** `/api/idea/:id/research-state`

**POST** `/api/idea/:id/research-state`

获取或更新研发状态机的当前状态。

Request:

```json
{
  "current_hypothesis": "当前假设",
  "excluded_paths": ["已排除路径"],
  "open_questions": ["待验证问题"],
  "verified_claims": ["已验证声明"]
}
```

### 17) 管道重定向 / Redirect Pipeline

**POST** `/api/idea/:id/redirect`

从指定步骤重新启动管道，可切换技术领域或追加查询词。

Request:

```json
{
  "restart_from": "Step3",
  "technical_domain": "新领域",
  "add_queries": ["额外查询词"],
  "reason": "重定向原因"
}
```

### 18) 批量对比 / Batch Compare Ideas

**POST** `/api/ideas/batch-compare`

```json
{
  "idea_ids": ["uuid-1", "uuid-2"]
}
```

### 19) 权利要求树 / Claim Tree

**GET** `/api/idea/:id/claim-tree`

返回可视化权利要求层级结构。

### 20) 迭代优化 / Iterate

**POST** `/api/idea/:id/iterate`

基于当前验证结果，自动迭代优化创意（跨轮次自动加载已排除路径负向约束）。

**GET** `/api/idea/:id/checkpoints`

获取创意的所有步骤级检查点快照列表及当前持久化的 `ResearchState`（含 `excluded_paths` 与 `open_questions`）。

**POST** `/api/idea/:id/checkpoint/rollback`

从指定历史步骤检查点（`version_id`）回滚上下文、支持局部覆盖描述/关键词或追加 `add_excluded_path` 负向约束，创建新分支并从 `target_step` 向后重跑。

### 21) 版本历史 / Versions

**GET** `/api/idea/:id/versions`

### 22) 分支列表 / Branches

**GET** `/api/idea/:id/branches`

### 23) 关键发现 / Findings

**GET** `/api/idea/:id/findings`

---

## 特征卡片接口 / Feature Cards APIs

> 创意方案的结构化拆解与对比工具。每张卡片记录一个技术方案的核心结构、工艺步骤等维度。

### 1) 获取特征卡片列表 / Get Feature Cards

**GET** `/api/ideas/:id/feature-cards`

Response:

```json
{
  "status": "ok",
  "cards": [
    {
      "id": "uuid",
      "idea_id": "uuid",
      "title": "方案 A",
      "description": "描述...",
      "novelty_score": 0.85,
      "technical_problem": "技术问题...",
      "core_structure": "核心结构...",
      "key_relations": "关键关系...",
      "process_steps": "工艺步骤...",
      "application_scenarios": "应用场景...",
      "created_at": "2026-01-01T00:00:00Z"
    }
  ]
}
```

### 2) 创建特征卡片 / Create Feature Card

**POST** `/api/ideas/:id/feature-cards`

Request (`CreateFeatureCardRequest`):

```json
{
  "title": "方案 A：基于卷积神经网络的检测方法",
  "description": "详细描述...",
  "novelty_score": 0.85,
  "technical_problem": "现有技术精度不足",
  "core_structure": "CNN + 注意力机制",
  "key_relations": "输入→卷积→池化→全连接→输出",
  "process_steps": "数据采集→预处理→模型训练→推理→后处理",
  "application_scenarios": "工业质检、医疗影像"
}
```

校验规则：
- `title` 必填，最长 500 字符

### 3) 卡片差异对比 / Card Diff

**GET** `/api/feature-cards/diff?a=ID_A&b=ID_B`

使用字符级 LCS（最长公共子序列）算法对比两张卡片的全部字段，返回结构化差异列表。

Response:

```json
{
  "status": "ok",
  "card_a": { "id": "uuid-a", "title": "方案 A" },
  "card_b": { "id": "uuid-b", "title": "方案 B" },
  "diff": {
    "title": [
      { "type": "equal", "text": "方案 " },
      { "type": "remove", "text": "A" },
      { "type": "add", "text": "B" }
    ],
    "description": [...],
    "novelty_score": { "a": "85.0", "b": "72.3", "delta": "-12.7" },
    "technical_problem": [...],
    "core_structure": [...],
    "key_relations": [...],
    "process_steps": [...],
    "application_scenarios": [...]
  },
  "diff_type": "structure",
  "novelty_significance": true,
  "novelty_reason": "核心结构采用了不同的技术方案"
}
```

差异类型（`diff_type`）：
- `structure` — 核心结构不同（新颖性意义高）
- `method` — 工艺/实施步骤不同（新颖性意义高）
- `parameter` — 参数级差异（新颖性意义低）
- `none` — 无显著差异

### 4) 自动生成特征卡片 / Auto-Generate Feature Cards

**POST** `/api/ideas/:id/feature-cards/generate`

优先使用快模型通道（60 秒超时）从创意描述与分析上下文自动提取 5 维特征卡片并入库；未配置快模型 Key、超时或解析为空时自动降级为确定性切分提取并入库。

### 5) 导出工程 BOM 交付包 (.xlsx) / Export Engineering BOM Delivery Pack

**GET** `/api/ideas/:id/delivery-pack/xlsx`

导出标准三 Sheet `.xlsx` 文件（Sheet 1：工程 BOM 清单；Sheet 2：电气控制 IO 表；Sheet 3：样机台架测试验收大纲），表头加粗底色并自动列宽、冻结首行。

### 6) 生成控制原型与闭环响应仿真 / Generate Control Prototype & Simulation

**POST** `/api/ideas/:id/control-prototype`

生成 IEC 61131-3 结构化文本（ST）功能块、多段标定映射表与闭环阶跃响应时序数据（`time_ms`、`setpoint`、`actual_value`、`metrics`）。

### 7) 批量 FTO 侵权风险扫描 / Batch FTO Scan

**POST** `/api/ideas/:id/fto-scan`

对项目与同领域专利库执行全面覆盖/等同原则批量 FTO 扫描，区分有效授权/已失效状态并返回红/黄/绿碰撞清单与按领域自适应的 3 套规避设计方案（零命中时诚实返回空列表，不兜底抓无关最近 20 件专利）。

**POST** `/api/ideas/:id/fto/adopt-design-around`

将用户采纳的 FTO 规避方案持久化写入 `research_states.excluded_paths` 与 `idea_memory`（`fto_adopted_design_arounds`），后续推演不会重走。

### 7.5) 实测实验数据回填与曲线 / CSV/TSV Experiment Data Backfill

- **POST** `/api/ideas/:id/experiments`：上传或粘贴 CSV/TSV 实测表格（`{ title, format?: "csv"|"tsv", raw_data, x_column?, notes? }`），严格校验有限实数、落库 `experiment_records` 并返回确定性统计、`[Exp:<id>]` 锚点及 SVG 预览。
- **GET** `/api/ideas/:id/experiments`：列出项目下已回填的实测实验记录与 `[Exp:<id>]` 锚点。
- **DELETE** `/api/ideas/:id/experiments/:exp_id`：按项目隔离删除指定实测实验记录。
- **GET** `/api/ideas/:id/experiments/:exp_id/svg`：直接输出 `image/svg+xml` 真实实测曲线图（自动嵌入 LaTeX 论文包、Word 稿与项目归档包）。

### 8) 一键导出全项目 5 目录归档包 / Export Full Project ZIP Archive

**GET** `/api/ideas/:id/archive/zip`

全内存流打包项目 5 个标准工程目录（调研与 FTO、CAD 与结构、控制与仿真、BOM 与交付、专利与论文草稿）。

### 9) SQLite 热备份导出与完整性校验 / SQLite Hot Backup & Check

- **POST** `/api/backup/export`：基于 `VACUUM INTO` 生成一致 `.db` 热备份快照下载。
- **POST** `/api/backup/check`：校验备份文件 SQLite 3 文件头与 `schema_version` 完整性。

### 11) 期刊投稿 LaTeX 打包与 Word 导出 / Journal Paper LaTeX Bundle & Word Export

- **GET** `/api/ideas/:id/paper/latex-bundle`：导出期刊投稿 LaTeX 打包 `.zip`（含 `main.tex`、`references.bib` 真实 DOI 文献库及 `figures/simulation_curve.svg` 仿真曲线图，置顶防破新颖性安全锁）。
- **GET** `/api/ideas/:id/paper/docx`：导出学术期刊排版 Word `.docx`（含防破新颖性安全锁提示、第 13 步实测/仿真数据表及真实 DOI 参考文献）。
### 10) 权利要求树编辑与第26条第4款自检 / Claim Tree Editor & Art. 26.4 Validator

- **POST** `/api/idea/:id/claim-tree`：新增或编辑单条权利要求节点（`claim_number`、`claim_type`、`parent_claim_id`、`content`）。
- **DELETE** `/api/idea/:id/claim-tree/:claim_id`：删除指定权利要求节点及其关联特征。
- **POST** `/api/ideas/:id/claims/validate`：执行形式语法（多项从属链、“所述XX”引用基础）与结合 `chunks_fts`/专家模型的专利法第26条第4款实施例支撑体检，返回逐条告警清单。

Response:

```json
{
  "status": "ok",
  "source": "ai_fast",
  "cards": [
    {
      "id": "uuid",
      "idea_id": "uuid",
      "title": "特征标题",
      "description": "描述...",
      "novelty_score": null,
      "technical_problem": "解决的技术问题...",
      "core_structure": "核心技术结构...",
      "key_relations": "关键关系...",
      "process_steps": "工艺步骤...",
      "application_scenarios": "应用场景...",
      "created_at": "2026-11-18T00:00:00Z"
    }
  ]
}
```

---

## 收藏夹接口 / Collections APIs

### 1) 列出所有收藏夹 / List Collections

**GET** `/api/collections`

Response:

```json
{
  "collections": [
    {
      "id": "uuid",
      "name": "核心专利",
      "description": "竞品核心专利集",
      "patent_count": 15,
      "created_at": "2026-01-01T00:00:00Z"
    }
  ]
}
```

### 2) 创建收藏夹 / Create Collection

**POST** `/api/collections`

```json
{
  "name": "核心专利",
  "description": "竞品核心专利集"
}
```

校验规则：
- `name` 必填，最长 100 字符

### 3) 删除收藏夹 / Delete Collection

**DELETE** `/api/collections/:id`

### 4) 获取收藏夹内专利 / Get Collection Patents

**GET** `/api/collections/:id/patents`

### 5) 添加专利到收藏夹 / Add Patent to Collection

**POST** `/api/collections/:id/add`

```json
{
  "patent_id": "uuid-or-number"
}
```

> 会先验证专利 ID 是否存在于数据库中。

### 6) 从收藏夹移除专利 / Remove Patent from Collection

**DELETE** `/api/collections/:id/remove/:patent_id`

### 7) 获取专利所属收藏夹 / Get Patent's Collections

**GET** `/api/patents/:patent_id/collections`

> ⚠️ 该端点在当前代码路由表中不存在（历史条目，issue #62）。以实际路由为准，勿据此调用。

---

## 标签接口 / Tag APIs

### 1) 添加标签 / Add Tag

**POST** `/api/patents/:patent_id/tags`

> ⚠️ 该端点在当前代码路由表中不存在（历史条目，issue #62）。以实际路由为准，勿据此调用。

```json
{
  "tag": "AI"
}
```

校验规则：
- `tag` 必填，最长 50 字符

### 2) 删除标签 / Remove Tag

**DELETE** `/api/patents/:patent_id/tags/:tag`

> ⚠️ 该端点在当前代码路由表中不存在（历史条目，issue #62）。以实际路由为准，勿据此调用。

### 3) 获取专利标签 / Get Patent Tags

**GET** `/api/patents/:patent_id/tags`

> ⚠️ 该端点在当前代码路由表中不存在（历史条目，issue #62）。以实际路由为准，勿据此调用。

Response:

```json
{
  "tags": ["AI", "机器学习"]
}
```

### 4) 列出所有标签 / List All Tags

**GET** `/api/tags`

Response:

```json
{
  "tags": [
    { "tag": "AI", "count": 10 },
    { "tag": "机器学习", "count": 5 }
  ]
}
```

---

## 聊天同步接口 / Chat Sync APIs

> 跨设备聊天记录同步，替代前端 `localStorage`，通过后端 SQLite 持久化。

### 1) 获取消息（分页）/ Get Messages

**GET** `/api/chat/:session_key?limit=50&offset=0`

Query 参数：
- `limit`（可选，默认 50，范围 1-200）
- `offset`（可选，默认 0）

校验规则：
- `session_key` 长度 1-255 字符

Response:

```json
{
  "status": "ok",
  "messages": [
    { "id": 1, "role": "user", "content": "Hello", "created_at": "..." }
  ],
  "total": 100,
  "limit": 50,
  "offset": 0
}
```

### 2) 保存消息 / Save Message

**POST** `/api/chat/:session_key/save`

```json
{
  "role": "user",
  "content": "Hello"
}
```

校验规则：
- `role` 必须是 `user | assistant | system`
- `content` 最长 50000 字符

### 3) 删除消息 / Delete Messages

**POST** `/api/chat/:session_key/delete`

删除指定会话的全部消息。

Response:

```json
{
  "status": "ok",
  "deleted": 5
}
```

---

## IPC 分类接口 / IPC Classification APIs

### 1) IPC 建议 / Suggest

**GET** `/api/ipc/suggest`

> ⚠️ 该端点在当前代码路由表中不存在（历史条目，issue #62）。以实际路由为准，勿据此调用。

### 2) IPC 树 / Tree

**GET** `/api/ipc/tree`

---

## 配置接口 / Settings APIs

### 1) 读取配置 / Get Settings

**GET** `/api/settings`

返回脱敏密钥与配置状态（支持多服务商独立 Key）:

```json
{
  "serpapi_key": "abcd****wxyz",
  "serpapi_key_configured": true,
  "ai_base_url": "https://open.bigmodel.cn/api/paas/v4",
  "ai_api_key": "abcd****wxyz",
  "ai_api_key_configured": true,
  "ai_model": "glm-4-flash",
  "ai_api_key_deepseek": "****",
  "ai_api_key_gemini": "****",
  "ai_api_key_zhipu": "****",
  "ai_api_key_anthropic": "****",
  "ai_api_key_xiaomi": "****",
  "ai_api_key_sensetime": "****",
  "ai_api_key_openrouter": "****",
  "gemini_cli_enabled": false
}
```

### 2) 保存 SerpAPI Key / Save SerpAPI

**POST** `/api/settings/serpapi`

```json
{ "api_key": "your-serpapi-key" }
```

### 3) 保存 AI 配置 / Save AI Config

**POST** `/api/settings/ai`

```json
{
  "base_url": "https://open.bigmodel.cn/api/paas/v4",
  "api_key": "your-ai-key",
  "model": "glm-4-flash"
}
```

---

## MCP Server（信息性说明 / Informational）

> MCP Server **不是** HTTP 端点，通过 stdio JSON-RPC 通信（`src/bin/mcp-server.rs`）。
> 作为轻量代理，内部调用主 Web 服务器 HTTP API。

### 可用工具 / Available Tools

| Tool Name | 内部调用 / Internal Call |
|---|---|
| `patent_search` | `POST /api/search` 或 `POST /api/search/online` |
| `patent_detail` | `GET /api/patent/enrich/{id}` |
| `patent_analyze` | `POST /api/ai/summarize` |
| `patent_compare` | `POST /api/ai/analyze-results` |
| `idea_validate` | `POST /api/idea/submit` |
| `patent_chat` | `POST /api/ai/chat` |
| `patent_threat_assessment` | `POST /api/ai/threat-assessment` |
| `patent_claim_chart` | `POST /api/ai/claim-chart` |
| `patent_multi_compare` | `POST /api/ai/compare-matrix` |

---

## 通用错误 / Common Errors

```json
{
  "status": "error",
  "message": "..."
}
```

常见错误码 / HTTP Status Codes：

| Status | 含义 / Meaning |
|---|---|
| 200 | 成功 / Success |
| 400 | 请求参数错误 / Bad Request |
| 404 | 资源不存在 / Not Found |
| 500 | 服务器内部错误 / Internal Server Error |

---

## 环境变量 / Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `INNOFORGE_PORT` | `3000` | HTTP 监听端口。更改后 OAuth 回调地址自动跟随。/ HTTP listen port. OAuth callback URL follows automatically. |
| `INNOFORGE_OAUTH_CALLBACK_URL` | *(由 `INNOFORGE_PORT` 推导)* | Google OAuth 重定向 URI。设置后覆盖 `INNOFORGE_PORT` 推导的地址。必须与 Google Cloud Console 中登记的授权重定向 URI 逐字匹配。/ Google OAuth redirect URI. Overrides `INNOFORGE_PORT`-derived URL. Must match the authorized redirect URI in Google Cloud Console. |
| `INNOFORGE_UPSTREAM_TIMEOUT_SECS` | `30` | 上游 HTTP 调用超时秒数（专利 API、Google OAuth、AI 模型探测）。/ Timeout in seconds for upstream HTTP calls. |
| `UMI_OCR_BASE_URL` | `http://127.0.0.1:1224` | Umi-OCR 本地 OCR 服务地址（扫描版 PDF/图片 OCR）。装在其它机器或端口时覆盖（issue #33）。/ Umi-OCR local OCR service URL for scanned PDFs and image OCR. |

---

## 覆盖索引（R23 新增 24 条） / Coverage Index

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/cad/status` | 查询 FreeCAD 引擎就绪状态 |
| POST | `/api/cad/start` | 启动/预热 FreeCAD 引擎 |
| POST | `/api/cad/draw` | 提交绘图指令，生成 CAD 产物 |
| GET | `/api/cad/artifacts` | 列出某上下文的 CAD 产物历史 |
| GET | `/api/cad/artifacts/:id/preview` | 取产物预览 PNG |
| GET | `/api/cad/artifacts/:id/download/:format` | 下载产物（fcstd/step） |
| GET | `/api/auth/google/url` | 生成 Google OAuth 授权跳转 URL |
| GET | `/api/auth/google/callback` | OAuth 回调 HTML（前端中转） |
| POST | `/api/auth/google/exchange` | 用授权码交换 access/refresh token |
| GET | `/api/auth/google/status` | 查询 Google OAuth 凭据/令牌状态 |
| GET | `/api/auth/gcloud/status` | 查询 gcloud CLI / ADC 状态 |
| POST | `/api/auth/gcloud/login` | 通过 gcloud CLI 或 ADC 登录获取令牌 |
| POST | `/api/ai/oa-discuss` | 审查意见多轮讨论 |
| POST | `/api/ai/oa-fetch-refs` | 从审查意见抽取对比文献标识 |
| POST | `/api/ai/oa-panel` | OA 分析面板聚合数据 |
| POST | `/api/ai/oa-generate-response-letter` | 生成正式答复函草稿 |
| POST | `/api/ai/oa-history-compare` | 对比当前与历史 OA 轮次 |
| POST | `/api/ai/oa-examiner-preview` | 预览审查员视角下的答复 |
| POST | `/api/ai/oa-defense-analysis` | 针对权项的抗辩分析 |
| POST | `/api/ai/oa-strategy-recommend` | 答复策略推荐 |
| POST | `/api/ai/oa-quality-score` | 答复质量评分 |
| POST | `/api/ai/oa-claim-simulate` | 修改权项的侵权模拟 |
| POST | `/api/ai/oa-collect-evidence` | 收集支持答复的证据 |
| POST | `/api/ai/oa-adversarial` | 对抗性反驳压力测试 |
| POST | `/api/ai/vision-figure-check` | 专利附图多模态标号与图文拓扑核对 |


## 1. CAD 接口 / `/api/cad/*`

> handler：`src/routes/cad.rs`；域类型：`src/patent.rs`（`CadDrawRequest`/`CadDrawResponse`/`CadArtifact`/`CadContextKind`/`CadAvailability`/`CadStatus`）。
> 所需配置：FreeCAD/AionCAD 引擎（`freecad_auto_start` 设置项控制是否自动启动）。

### GET `/api/cad/status`

- 请求：无 body。
- 成功响应（`200`）：

```json
{ "availability": "ready", "message": "..." }
```

`availability` ∈ `ready` | `starting` | `unavailable` | `unsupported`。

- 失败：本端点不返回错误体（始终 200）。

### POST `/api/cad/start`

- 请求：无 body。
- 成功响应（`200`）：同 `/api/cad/status` 的 `CadStatus` 对象。

### POST `/api/cad/draw`

- 请求（`CadDrawRequest`）：

```json
{
  "context_kind": "idea",
  "context_id": "CN990001001A",
  "prompt": "画一个 40x30x10 的长方体",
  "conversation_context": "可选上下文文本",
  "parent_artifact_id": null
}
```

| 字段 | 类型 | 必填 | 说明 |
|---|---|---|---|
| `context_kind` | enum `idea`/`patent`/`oa` | 是 | 上下文类型 |
| `context_id` | string | 是 | 上下文 ID（非空） |
| `prompt` | string | 是 | 绘图指令（非空） |
| `conversation_context` | string | 否 | 上下文文本，默认空 |
| `parent_artifact_id` | string\|null | 否 | 父版本 ID，用于派生新版本 |

- 成功响应（`200`，`CadDrawResponse`）：

```json
{
  "artifact": {
    "id": "<uuid>",
    "context_kind": "idea",
    "context_id": "CN990001001A",
    "parent_artifact_id": null,
    "revision": 0,
    "prompt": "画一个 40x30x10 的长方体",
    "assumptions": ["单位毫米"],
    "preview_rel_path": "...",
    "fcstd_rel_path": "...",
    "step_rel_path": null,
    "validation": { "valid": true, "fixed": false, "issues": [] },
    "created_at": ""
  },
  "warnings": []
}
```

- 失败响应（`CadApiError` → `{ "code": "...", "error": "..." }`）：

| HTTP | code | 触发条件 |
|---|---|---|
| 400 | `invalid_request` | prompt 或 context_id 为空 |
| 400 | `parent_not_found` | parent_artifact_id 不存在 |
| 400 | `parent_context_mismatch` | 父版本不属于当前上下文 |
| 503 | `freecad_unavailable` | 引擎无法就绪 |
| 503 | `draw_failed` | 绘图调用失败 |
| 500 | `save_failed` / `parent_read_failed` | DB 读写失败 |

### GET `/api/cad/artifacts`

- 请求（query，`CadHistoryQuery`）：`context_kind`（enum）、`context_id`（string，非空）。
- 成功响应（`200`）：`{ "artifacts": [CadArtifact, ...] }`。
- 失败：`400 invalid_request`（context_id 空）/ `500 history_failed`。

### GET `/api/cad/artifacts/:id/preview`

- 路径参数：`id`（产物 ID）。
- 成功响应（`200`）：`image/png` 二进制。
- 失败：`404 artifact_not_found` / `404 file_not_found` / `400 invalid_path` / `500 root_unavailable`。

### GET `/api/cad/artifacts/:id/download/:format`

- 路径参数：`id`、`format` ∈ `fcstd` | `step`。
- 成功响应（`200`）：对应 MIME 的二进制，带 `Content-Disposition: attachment`。
- 失败：`404 step_unavailable`（无 STEP 文件）/ `400 invalid_format` / `404 artifact_not_found` / `404 file_not_found`。


---

## 2. 认证接口 / `/api/auth/*`

> handler：`src/routes/auth.rs`。所需配置：Google OAuth Client ID/Secret（设置页或 `/api/settings`），或本机 gcloud CLI / ADC 文件。

### GET `/api/auth/google/url`

- 请求：无 body。
- 成功响应（`200`）：

```json
{ "url": "https://accounts.google.com/o/oauth2/v2/auth?...", "redirect_uri": "http://127.0.0.1:3000/api/auth/google/callback" }
```

- 失败响应（`200`，业务错误内联）：`{ "error": "请先在设置页填写 Google OAuth Client ID" }`（未配置 client_id 时）。

### GET `/api/auth/google/callback`

- 请求：URL query `code`（由 Google 回跳带入）。
- 响应（`200`）：`text/html` 页面，内嵌 JS 将 `code` POST 到 `/api/auth/google/exchange` 并展示结果。无 JSON body。

### POST `/api/auth/google/exchange`

- 请求：

```json
{ "code": "<授权码>" }
```

- 成功响应（`200`）：

```json
{ "status": "ok", "message": "Google 账号认证成功！", "expires_in": 3600, "has_refresh_token": true }
```

- 失败响应（`200`，业务错误内联）：

| error 文案 | 触发条件 |
|---|---|
| `无效的 JSON 请求体` | body 非合法 JSON |
| `缺少授权码` | 无 `code` 字段 |
| `未配置 Google OAuth 凭据，请先在设置页填写` | client_id/secret 为空 |
| `令牌交换失败: <详情>` | Google token 端点返回非 2xx |
| `网络请求失败: <详情>` | 上游请求异常 |

### GET `/api/auth/google/status`

- 请求：无 body。
- 成功响应（`200`）：

```json
{
  "has_credentials": true,
  "has_token": true,
  "token_expired": false,
  "token_expiry": 1730000000,
  "client_id_set": true,
  "client_secret_set": true,
  "refresh_token_set": true,
  "auth_mode": "oauth"
}
```

- 无独立失败响应（始终 200，字段反映当前状态）。

### GET `/api/auth/gcloud/status`

- 请求：无 body。
- 成功响应（`200`）：

```json
{
  "gcloud_available": true,
  "adc_file_exists": true,
  "adc_file_path": "/root/.config/gcloud/application_default_credentials.json",
  "adc_type": "authorized_user",
  "adc_email": "robot@example.com",
  "is_gcloud_mode": false,
  "has_token": true,
  "token_expired": false
}
```

- 无独立失败响应（始终 200）。

### POST `/api/auth/gcloud/login`

- 请求：无 body。
- 成功响应（`200`）：

```json
{ "status": "ok", "message": "✅ gcloud CLI 认证成功！", "method": "gcloud_cli", "expires_in": 3600 }
```

- 失败响应（`200`，业务错误内联）：`{ "status": "error", "message": "无法保存 Google 认证状态，请稍后重试。" }`（DB 持久化失败时）；gcloud CLI 不可用且 ADC 不可用时返回对应错误文案。


---

## 3. 审查意见 AI 接口 / `/api/ai/oa-*`

> handler：`src/routes/ai.rs`。请求体均为 `application/json`（`Json<serde_json::Value>`，字段名取自代码中 `req["..."]` / `req.get("...")` 访问）。
> 所需配置：OpenAI 兼容下游（`api_key`/`base_url`/`model`）；部分端点额外读取 DB 中的专利/历史记录。
> 通用失败：缺关键字段时返回 `200` + `{ "error": "<message>" }`（业务级，非 HTTP 错误码）。

### POST `/api/ai/oa-discuss`

- 请求字段（从代码读取）：`message`、`patent_number`、`oa_text`、`oa_type`、`office_action`、`analysis`、`discussion`、`discussion_id`、`applicant_name`、`file_name`、`file_type`、`content`。
- 成功响应（`200`）：`{ "reply": "...", "discussion_id": "...", ... }`（AI 回复与讨论状态）。
- 失败：缺 `message` 或上下文时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-fetch-refs`

- 请求字段：`oa_text`（审查意见全文）。
- 成功响应（`200`）：`{ "references": [ { "number": "...", "title": "..." }, ... ] }`。
- 失败：`oa_text` 为空时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-panel`

- 请求字段：`my_patent`、`oa_text`、`refs`。
- 成功响应（`200`）：面板聚合对象（含分析摘要、轮次、建议等）。
- 失败：缺关键字段时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-generate-response-letter`

- 请求字段：`analysis`、`discussion`、`discussion_id`、`oa_date`、`oa_full_text`、`oa_type`、`office_action`、`case_meta`、`current_claims`（可选）。
- `current_claims` 是「审查所针对的那版权项」全文。填了，核验门才会做「删限定／改限定＝扩大保护范围」方向；不填时产物里会写「修改稿扩范围方向未核验」，只做专利法第33条的新增内容核验。答复页按专利号查到库内专利后，会把该记录的 `claims` 回填进这个输入框（已有手填内容时不覆盖）。
- 成功响应（`200`）：`{ "letter": "...", ... }`（正式答复函草稿）。
- 失败：缺关键字段时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-history-compare`

- 请求字段：`patent_id`、`current_oa_text`、`current_oa_type`。
- 成功响应（`200`）：`{ "diff": "...", "rounds": [...], ... }`。
- 失败：缺 `patent_id` 时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-examiner-preview`

- 请求字段：`my_patent`、`oa_text`、`response_text`。
- 成功响应（`200`）：`{ "preview": "...", ... }`（审查员视角预览）。
- 失败：缺关键字段时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-defense-analysis`

- 请求字段：`my_patent`、`claims`。
- 成功响应（`200`）：`{ "defense": [...], ... }`。
- 失败：缺关键字段时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-strategy-recommend`

- 请求字段：`my_patent`、`oa_text`、`oa_type`、`refs`。
- 成功响应（`200`）：`{ "strategies": [...], ... }`。
- 失败：缺关键字段时返回 `{ "error": "..." }`。

### GET `/api/ai/models?provider=<key>`

设置页「查询可用模型」用。不带 `provider` 时并发探测**已配置的 `AI_BASE_URL`** 与内置已知服务商；带 `provider` 时只探该服务商（issue #98）。

- 顶层 `status` 只在该次探测**真的拿到至少一个模型**时才为 `ok`；全部失败/超时为 `error`，不再出现"零模型也报 ok"的假绿灯。
- 每个 provider 条目带 `status`（`ok` / `error` / `timeout`）与 `error` 原因串：连不上给 `Connection failed: …`，`401/403` 归一为 `Authentication failed (invalid API key)`，其它状态码给 `HTTP <code>`。
- 失败条目仍然返回 `models: []`、`count: 0`，前端可据此区分"确实没有模型"与"探测失败"。

### POST `/api/ai/oa-quality-score`

- 请求字段：`my_patent`、`oa_text`、`response_text`。
- 成功响应（`200`）：模型输出被解析为结构化数值（issue #100）。字段：

| 字段 | 出现条件 | 含义 |
|---|---|---|
| `status` | 总是 | `ok`（调用完成）或 `error`（模型自身报错） |
| `parsed` | 总是 | 模型输出是否成功解析为结构化评分；**解析失败为 `false`，不再伪造成功** |
| `score` | `parsed=true` | 总分（数值，`f64`） |
| `max` | `parsed=true` | 满分，固定 `10.0` |
| `dimensions` | `parsed=true` | 各维度数组 `[{name, score, comment}]` |
| `grade` / `weaknesses` / `suggestions` | `parsed=true` | 透传模型给出的等级、薄弱点与建议 |
| `out_of_bounds` / `warning` | 分数越出 `[0, 10]` | 标记越界并给出原因，不静默接受 |
| `raw` | 总是 | 模型原始输出文本（供人工核对） |
| `error` | `parsed=false` 或 `status=error` | 未能解析/后端报错的原因 |

- 旧形态 `{ "score": { "raw": "<文本>" } }`（把未解析原文塞进 `score.raw` 冒充成功）已废除。
- **模板契约（#106 B 方案）**：`templates/office_action_response.html` 两处 `qualityScore()` 均读上述新字段。`parsed===false` 时显示 `oa.quality.parseFailed`（中英双语，`static/i18n.js`），禁止 `undefined`/`NaN`/`0/10` 冒充分数。越界分数保留原值并显示 `out_of_bounds`/`warning` 告警。
- 失败：缺关键字段时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-claim-simulate`

- 请求字段：`original_claims`、`modified_claims`、`oa_text`、`refs`。
- 成功响应（`200`）：`{ "simulation": [...], ... }`。
- 失败：缺关键字段时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-collect-evidence`

- 请求字段：`my_patent`、`oa_text`、`refs`。
- 成功响应（`200`）：`{ "evidence": [...], ... }`。
- 失败：缺关键字段时返回 `{ "error": "..." }`。

### POST `/api/ai/oa-adversarial`

- 请求字段：`my_patent`、`oa_text`、`claims`、`refs`、`rounds`、`focus`、`goal_threshold`。
- 成功响应（`200`）：`{ "rounds": [...], "survived": <bool>, ... }`。

### POST `/api/ai/vision-figure-check`

- 请求字段：`patent_id`（可选）、`spec_text`（可选）、`image_base64_urls`（可选，Base64 Data URL 数组）。
- 成功响应（`200`）：`FigureAnalysisResult`（含 `status`、`vision_model_used`、`parts`、`relations`、`consistent_pairs`、`discrepancies`、`stage_d_rebuttal_context`；无可用视觉模型时优雅降级为 `"degraded"` 并返回确定性文本拓扑）。

### POST `/api/ai/oa-feature-matrix`

- 请求字段：`claims`、`spec_text`、`refs`（D1/D2/D3 数组）。
- 成功响应（`200`）：`MultiDocFeatureMatrix`（原子特征列表、本案 A33 锚点、D1/D2/D3 公开状态与结合障碍）。

### POST / GET `/api/oa/:case_id/export/docx`

- 推荐使用 **POST**（JSON 体 `{ old_claims, new_claims, anchor_note, statement }`，避免敏感权要进入 GET URL）；保留 GET 向后兼容。
- 导出原生 Word 修订模式（`word/settings.xml` 启用 `<w:trackRevisions/>`）OA 三件套 `.docx`：
  1. 《一、权利要求书修改对照页》（`<w:del>/<w:delText>` + `<w:strike/>` 与 `<w:ins>` + `<w:u w:val="single"/>`，逐条权利要求独立 `<w:p>`）；
  2. 《二、权利要求书替换页（干净稿）》；
  3. 《三、意见陈述书》（Markdown 标题/加粗/表格渲染为原生 OOXML）。
- 失败：内部错误返回 `500` 及错误信息。

---


---

---

## 4. OA 期限 / 轮次 / 历史 / 讨论 / 导出

> 这一组是审查意见（OA）工作流的数据面。期限计算以 `src/oa_deadline.rs` 为唯一数据源；轮次记录以 `oa_rounds` 表为准。

### GET `/api/oa/deadline-table`

返回各类 OA 的法定答复期限（唯一数据源，前端不应自行硬编码）。表体由 `VALID_OA_TYPES` 逐项链 `deadline_spec()` 生成，与推算端点共用同一判据，**不会再出现"表里一套、算的是另一套"**（issue #99）。顶层同时返回 `valid_types`，供调用方先校验 `oa_type` 再取期限。

```json
{
  "deadline_table": {
    "first_exam":             { "kind": "Months",  "value": 4 },
    "second_rejection":       { "kind": "Months",  "value": 2 },
    "reject_review":          { "kind": "Months",  "value": 3 },
    "reexamination_request":  { "kind": "Months",  "value": 3 },
    "reexamination_decision": { "kind": "Months",  "value": 3 },
    "admin_lawsuit":          { "kind": "Months",  "value": 3 },
    "abnormal":               { "kind": "WorkDays", "value": 15 }
  },
  "valid_types": ["first_exam", "second_rejection", "reject_review", "reexamination_request", "reexamination_decision", "admin_lawsuit", "abnormal"]
}
```

### GET `/api/oa/compute-deadline?oa_type=<type>&date=YYYY-MM-DD`

按"发文日"推算届满日。`date` 不合法时返回 `{ "error": "Invalid date format, expected YYYY-MM-DD" }`。

`oa_type` **必须是上表 `valid_types` 之一**。未知类型不再静默按 4 个月推算（那会把期限算晚，是最危险的方向）：现在标记为未识别，并按**最短合法期限 2 个月**兜底，同时返回告警文本，调用方必须把它当作"参数错误"处理而不是当成合法期限使用（issue #99）。

响应字段（`DeadlineResult`）：

| 字段 | 含义 |
|---|---|
| `dispatch_date` | 发文日（原样返回） |
| `service_date` | 送达日（电子送达＝发文日，不加邮路推定） |
| `deadline` | 届满日 |
| `days_left` | 剩余天数，负数表示已逾期 |
| `total_days` | 发文日到届满日的总天数 |
| `is_urgent` | 是否临近期限（≤7 天） |
| `spec` | 期限规格（`Months(n)` / `WorkDays(n)`） |
| `recognized` | `oa_type` 是否为合法值；`false` 表示本次结果是兜底值 |
| `warning` | 未识别时给出 `unknown oa_type '<值>', using conservative default (shortest period)`；识别时为 `null` |

### GET `/api/oa/rounds/:patent_id`

返回某专利的全部 OA 轮次：`{ "status": "ok", "patent_id": "...", "rounds": [...], "count": N }`。

### POST `/api/oa/rounds`

登记一轮 OA。必填：`patent_id`、`round_type`；`round_number` 由服务端自动计算。

- `round_type` 仅允许：`first_rejection`、`second_rejection`、`reexamination`、`office_action`、`first_exam`、`abnormal`、`reject_review`；非法值返回 `{ "status": "error", "message": "Invalid round_type: '…'. Allowed values: …" }`。
- 可选：`oa_date`、`oa_text`、`response_date`、`response_text`、`result`、`result_date`、`strategy_used`、`quality_score`（数值）、`notes`。
- 成功：`{ "status": "ok", "round": {…}, "message": "OA round created" }`。

### PUT `/api/oa/rounds/update/:id`

按 id 局部更新一轮 OA，只更新请求里出现的字段；记录不存在返回 `{ "status": "error", "message": "OA round not found" }`。

### GET `/api/oa/:case_id/rounds/diff`

跨轮次 OA 视图漂移与禁止反言一致性比对，返回时间线演化节点（`timeline`）、相邻轮次差异（`transitions`）、审查员隐含/明确认可特征（`accepted_features`）、新增对比文件 D3/D4（`newly_introduced_prior_art`）、驳回理由漂移（`new_rejection_grounds`）、禁止反言红线（`consistency_redlines`）及用于 AI 提示词注入的 `prompt_constraints_block`。

### GET `/api/oa/history/all` 与 GET `/api/oa/history/:patent_number`

均返回 `{ "status": "ok", "analyses": [...] }`。`/history/all` 最多返回 100 条（按时间倒序）；`/history/:patent_number` 按专利号过滤。

> ⚠️ `GET /api/oa/history/detail/:id` 目前被错误绑定到“列出全部”的 handler，`:id` 会被忽略（见 issue #88）。排查时不要依赖它。

### POST `/api/oa/export-docx`

把答复正文导出为 DOCX（服务端生成，返回 base64）。

### POST `/api/export/docx`

通用 Markdown 专业报告导出 Word（`.docx` 二进制流，支持标题、加粗/行内代码、列表、引用块、代码块与原生 Word 表格，带 UTF-8 `Content-Disposition`）。

- 请求：`{ "response_text": "…", "patent_number": "…", "applicant": "…", "oa_type": "…" }`；`response_text` 必填且不超过 50,000 字符。
- 成功：`{ "status": "ok", "docx": "<base64>" }`；失败：`{ "error": "…" }`。
- 注意：响应是 JSON 里的 base64，不是二进制流。

## 覆盖索引（R23 续：OA 17 条） / Coverage Index

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/oa/deadline-table` | 法定答复期限表（唯一数据源） |
| GET | `/api/oa/compute-deadline` | 按发文日推算届满日 |
| GET | `/api/oa/history/all` | 全部 OA 分析历史（≤100 条） |
| GET | `/api/oa/history/:patent_number` | 某专利的 OA 分析历史 |
| GET | `/api/oa/history/detail/:id` | 单条详情（当前实现有缺陷，见 #88） |
| POST | `/api/oa/history/:id/delete` | 删除一条 OA 分析记录 |
| GET | `/api/oa/history/:patent_number/diff` | 一审/二审差异对比 |
| GET | `/api/oa/discussions/:patent_number` | 某专利的 OA 讨论会话列表 |
| GET | `/api/oa/discussions/:patent_number/:discussion_id` | 单个讨论会话详情 |
| POST | `/api/oa/discussions/import` | 导入讨论会话 |
| POST | `/api/oa/export-docx` | 答复正文导出 DOCX（base64） |
| POST | `/api/export/docx` | 通用 Markdown 专业报告导出 Word（`.docx` 二进制） |
| POST | `/api/oa/export` | 分析结果服务端导出 |
| GET | `/api/oa/export/:filename` | 下载已导出的文件 |
| GET | `/api/oa/rounds/:patent_id` | 某专利的 OA 轮次列表 |
| POST | `/api/oa/rounds` | 登记一轮 OA |
| PUT | `/api/oa/rounds/update/:id` | 局部更新一轮 OA |
| GET | `/api/oa/:case_id/rounds/diff` | 多轮 OA 视图漂移与禁止反言一致性比对 |
| GET | `/api/oa/timeline/:patent_id` | 某专利的 OA 时间线 |


## R24 续补：配置 / 聊天记录 / 收藏夹 / 标签 / IPC（19 条）

> 本节的字段与错误码直接从 handler 读出（不是按命名臆测）。失败的响应形状有两套：本节的配置/聊天类返回 `{"status":"error","message":"…"}`，收藏夹/标签类返回 `{"error":"…"}`（历史遗留），接入方两种都要处理。

### GET `/api/version`

返回当前运行的版本与构建元信息，适合做部署核对（“跑的是不是新提交/新模板”）。

```json
{
  "version": "0.9.17",
  "git_commit": "41bb5fb…",
  "git_branch": "main",
  "build_time": "2026-10-20T12:00:00Z",
  "db_path": "D:\\TEMP\\innoforge\\innoforge.db",
  "templates": {
    "office_action_response.html": { "sha256": "…", "bytes": 123456 },
    "compare.html": { "sha256": "…", "bytes": 23456 }
  }
}
```

- `git_commit` / `git_branch` / `build_time` 由构建脚本注入；未注入时可能是 `unknown`。
- 模板的 `sha256` 是编译期算的，用来确认二进制里烤进去的是哪版模板。
- 无参数、无鉴权。

### POST `/api/settings/cad`

保存 FreeCAD 桥接工作区与自动启动开关。

请求：

```json
{ "workspace": "D:\\cad\\workspace", "auto_start": false }
```

- `workspace` 为空串表示清除；非空必须是**绝对路径**、路径存在，且目录内含 `bootstrap_bridge.ps1`。
- `workspace` 上限 1024 字符（按字符数）。
- 成功：`{"status":"ok"}`；失败：`{"status":"error","code":"…"}`，`code` 取值：

| code | 含义 |
|---|---|
| `workspace_too_long` | 超过 1024 字符 |
| `workspace_not_absolute` | 不是绝对路径 |
| `workspace_not_found` | 路径无法 canonicalize（不存在/无权限） |
| `workspace_invalid` | 目录里没有 `bootstrap_bridge.ps1` |
| `save_failed` | SQLite 写入失败（服务端日志有详情） |

### GET `/api/settings/serpapi/balance`

用已配置的**第一个** SerpAPI key 查询 `https://serpapi.com/account.json`（30 秒超时；网络查询在独立线程执行）。

成功：

```json
{
  "status": "ok",
  "plan_name": "Free",
  "searches_per_month": 250,
  "this_month_usage": 12,
  "remaining": 238,
  "total_usage": 12,
  "key_count": 1
}
```

`remaining = max(searches_per_month - this_month_usage, 0)`。未配置 key、连接失败或超时返回 `{"status":"error","message":"…"}`（超时文案含“>30s”）。

### 聊天记录 / Chat Records

**GET** `/api/chat/:session_key`

分页读取某会话的消息（按时间正序）。查询参数 `limit`（默认 50，钳制到 1–200）、`offset`（默认 0）。`session_key` 必须非空且 ≤255 字节。

```json
{ "status": "ok", "messages": [ … ], "total": 123, "limit": 50, "offset": 0 }
```

**POST** `/api/chat/:session_key/save`

保存一条消息。请求 `{ "role": "user|assistant|system", "content": "…" }`；`role` 只接受这三个值，`content` 上限 50000（按 UTF-8 字节校验）。成功返回 `{"status":"ok","message_id":123}`。

**POST** `/api/chat/:session_key/delete`

删除该会话的全部消息，成功返回 `{"status":"ok","deleted":N}`。

### 收藏夹 / Collections

| 端点 | 请求 | 成功响应 |
|---|---|---|
| **GET** `/api/collections` | — | `{"collections":[{"id","name","description","patent_count","created_at"}]}` |
| **POST** `/api/collections` | `{"name":"…","description":"…"}` | `{"status":"ok","id":"…","name":"…"}` |
| **DELETE** `/api/collections/:id` | — | `{"status":"ok"}` |
| **GET** `/api/collections/:id/patents` | — | `{"patents":[…]}` |
| **POST** `/api/collections/:id/add` | `{"patent_id":"…"}` | `{"status":"ok"}` |
| **DELETE** `/api/collections/:id/remove/:patent_id` | — | `{"status":"ok"}` |

- 收藏夹 `name` 必填，上限 100 字节（按 UTF-8 字节校验，不是字符数）。
- `add` 会先校验专利存在，不存在返回 `{"error":"专利不存在"}`。
- 本组失败统一为 `{"error":"…"}`，**没有** `status` 字段。

### 标签 / Tags

| 端点 | 请求 | 成功响应 |
|---|---|---|
| **GET** `/api/patents/:id/tags` | — | `{"tags":["tag1","tag2"]}` |
| **POST** `/api/patents/:id/tags` | `{"tag":"…"}` | `{"status":"ok"}` |
| **DELETE** `/api/patents/:id/tags/:tag` | — | `{"status":"ok"}` |
| **GET** `/api/patents/:id/collections` | — | `{"collection_ids":["…"]}` |
| **GET** `/api/tags` | — | `{"tags":[{"tag":"…","count":3}]}` |

标签名必填、上限 50 字节。路径里的 `:tag` 需要做 URL 编码（含空格/中文的标签）。

### IPC 分类 / IPC Classification

**GET** `/api/ipc/tree`

从库内专利的 IPC 代码聚合出三级树（部 / 大类 / 小类），计数按出现次数累加：

```json
{
  "status": "ok",
  "total_codes": 42,
  "sections": [
    {
      "code": "G",
      "name": "Physics / 物理",
      "count": 20,
      "classes": [
        { "code": "G06", "count": 15,
          "subclasses": [ { "code": "G06N", "count": 9 } ] }
      ]
    }
  ]
}
```

**GET** `/api/ipc/:code/patents`

按 IPC 代码**前缀**查专利；代码会 `trim` 并转大写。返回 `{"status":"ok","code":"G06N","count":N,"patents":[…]}`。

### 覆盖索引（R24 续：19 条）

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/version` | 版本 / commit / 模板 sha256 |
| POST | `/api/settings/cad` | 保存 FreeCAD 工作区与自动启动 |
| GET | `/api/settings/serpapi/balance` | SerpAPI 余额（30s 超时） |
| GET | `/api/chat/:session_key` | 会话消息分页读取 |
| POST | `/api/chat/:session_key/save` | 保存一条消息 |
| POST | `/api/chat/:session_key/delete` | 清空会话消息 |
| GET | `/api/collections` | 收藏夹列表（含 patent_count） |
| POST | `/api/collections` | 新建收藏夹 |
| DELETE | `/api/collections/:id` | 删除收藏夹 |
| GET | `/api/collections/:id/patents` | 收藏夹内专利 |
| POST | `/api/collections/:id/add` | 加入专利（先校验存在） |
| DELETE | `/api/collections/:id/remove/:patent_id` | 移出专利 |
| GET | `/api/patents/:id/tags` | 某专利的标签 |
| POST | `/api/patents/:id/tags` | 添加标签（≤50 字节） |
| DELETE | `/api/patents/:id/tags/:tag` | 删除标签 |
| GET | `/api/patents/:id/collections` | 某专利所属收藏夹 id |
| GET | `/api/tags` | 全部标签及计数 |
| GET | `/api/ipc/tree` | 库内专利的 IPC 三级树 |
| GET | `/api/ipc/:code/patents` | 按 IPC 前缀查专利 |

## R27 续补：分析 / 外部抓取 / 上传 / 创意记忆（27 条）

> 本节补齐前几轮「待覆盖」剩下的端点。字段与错误形状按 handler 实读；以 `Json<serde_json::Value>` 接收的端点，键名以 [`API-CONTRACTS.md`](API-CONTRACTS.md) 的抽取结果为准（那里逐条标了源码行）。

### 搜索导出 / 混合检索

**POST** `/api/search/export/xlsx`

把本地库按 `SearchRequest` 检索（最多 **10 000** 条），生成 `.xlsx` 下载。

- 请求体与 `POST /api/search` 相同（`SearchRequest`，字段见 `API-CONTRACTS.md`）。
- 成功：`200` + `Content-Type: application/vnd.openxmlformats-officedocument.spreadsheetml.sheet`，`Content-Disposition: attachment; filename="patents_YYYYmmdd_HHMMSS.xlsx"`。
- 列：Patent No. / Title / Applicant / Inventor / Filing Date / Country / Abstract（摘要截前 200 字符）。
- 生成失败：`500` + 纯文本 `Failed to generate Excel: …`。
- 只查**本地库**，不出网；没有结果时返回只有表头的文件。

**POST** `/api/search/source`

检索空间透明化面板单源定向补搜（v0.9.67）：对指定数据源（`serpapi` / `google_patents_xhr` / `epo_ops` / `openalex` / `semantic_scholar` / `pubmed`）执行单源补搜，返回 `patents`、`attempts`、`ipc_anchors` 与 `craap_scores`。

**POST** `/api/search/omni`

AI 全域无感混搜（v0.9.78）：支持 `scope = "omni"`（并行聚合本地知识库 + 在线专利 + OpenAlex / Semantic Scholar 学术论文，自动用轻量 AI 扩写英文专业检索词并跨源去重）与 `scope = "academic"`（并行专搜 OpenAlex / Semantic Scholar / PubMed 学术论文），返回体裁标签 `literature_kind`、多源互证 `corroborated_sources`、`ai_expanded_terms` 与 `source_breakdown`。

**POST** `/api/search/vector`

BM25 + 向量相似度的 RRF 融合检索（支持可选 `ipc` 子空间前缀过滤，返回 `ipc_anchors` 与 `craap_scores`）。

```json
{ "query": "…", "limit": 20, "rrf_k": 60 }
```

- `query` 为空 → `{"error":"查询不能为空"}`（HTTP 200）。
- 向量层用 TF-IDF 嵌入与 `patents_embedding` 里的缓存比对，余弦相似度 > 0.1 才计入；库内没有嵌入时只剩 BM25 一路。
- 成功：`{"patents":[{"id","patent_number","title","applicant","inventor","relevance_score","fused_score"}],"total","source":"hybrid","method":"rrf","rrf_k","bm25_count","vector_count"}`。
- `relevance_score` 是 `fused_score × 100` 的展示值，不是概率；排序以 `fused_score` 为准。

### 专利：外部抓取 / 法律状态 / PDF / 图片

**GET** `/api/patent/enrich-free/:id`

对库里已有专利做一次免费全文富化（Google Patents 免费抓取，走 `search::enrichment` 统一核心）。

- `id` 由富化核心解析，内部 ID 或专利号均可。
- `status`：`ok`（含 `patent`）、`cooldown`（`message` + `remaining_secs`）、`error`（`message`：专利不存在或抓取失败）。
- 处于冷却时**不重试、不等待**，直接返回剩余秒数。

**GET** `/api/patent/lookup/:number?fetch=true`

按专利号查本地库（先归一化号，再按原串兜底）。

- `fetch=true` 且本地没有时，用 EPO 抓取，成功后入库并计算向量嵌入。
- 成功：`{"status":"ok","patent":{"patent_number","title","abstract_text","description","claims","applicant","inventor"}}`。
- 本地没有且未要求抓取：`{"status":"error","message":"Patent not found in local DB"}`（HTTP 200）。

**POST** `/api/patent/lookup-or-fetch`

同上，但**总是**先本地、再 EPO 抓取。

```json
{ "patent_number": "CN…" }
```

- 成功多一个 `source`：`"local"` 或 `"online"`；抓取失败 `{"status":"error","message":"在线抓取失败: …"}`；空号 `{"status":"error","message":"请输入专利号"}`。
- 抓取成功但缓存失败时，仍返回 `source:"online"` 的上游原始数据。

**GET** `/api/patent/:id/legal-status`

三级降级查法律状态：Google Patents（SerpAPI）→ 搜狗国知局公告 → 未知。

- `:id` 按**专利号**使用，不是内部 ID。
- 成功：`{"status":"ok","result":{"patent_number","current_status","events":[{"title","date",…}],"source","updated_at"}}`。
- 全部来源失败不报错：`current_status="未知"`、`source="none"`、`events=[]`——这是「没查到」，不是「无法律状态」。
- 查到非空状态时，把前 5 条事件写回本地专利的 `legal_status` 字段。

**GET** `/api/patent/pdf/:id`

生成可打印的 HTML 页（浏览器「打印 → 另存为 PDF」），不是 PDF 二进制。

- 专利不存在：`404` + `text/html` 的 `<h1>Patent not found</h1>`。
- 说明书或权利要求不足 50 字符时，先尝试免费富化，再尝试 SerpAPI，然后渲染。
- 成功：`200` + `text/html; charset=utf-8`。

**POST** `/api/patent/pdf/extract-text`

`multipart/form-data`：可传 `file`（PDF，≤20 MB），或用 `patent_id` 让服务端下载该专利的 `pdf_url`。

- 逐页提取，无文字的页会被过滤；逐页提取失败时退化为整篇提取，并把 `method` 标为 `standard_fallback`。
- 成功：`{"status":"ok","pages":[{"page","text","char_count"}],"page_count","total_chars","full_text"}`。
- 缺 `%PDF-` 签名、找不到可下载 PDF、缺参数：`{"error":"…"}`（HTTP 200）。

**GET** `/api/patent/image-proxy?url=…`

绕开专利图片域名的网络限制，只代理**白名单域名**：`patentimages.storage.googleapis.com`、`worldwide.espacenet.com`、`image.patent.k.sogou.com`。

- 只接受 HTTPS、默认 443 端口、URL 不能带账号密码；不跟随重定向。
- 上游非 2xx、类型不在允许的图片 MIME、超过 20 MiB：`502` + 纯文本原因。
- 域名或协议不合规：`403`；缺 `url`：`400`。
- 成功：上游图片字节原样返回（保留上游图片 MIME）。

### 上传

**POST** `/api/upload/extract`

`multipart/form-data` 的 `file` 字段（≤10 MB），把附件转成文本供后续 AI 分析。

- 支持 PDF / DOCX / TXT / 图片（png/jpg/jpeg/gif/bmp/webp）。类型优先按**文件头魔数**判断，扩展名只在魔数不认识时兜底（中文文件名的历史问题见 #97）。
- 图片走 AI 视觉描述；PDF 文本不足 100 字符时用 AI 视觉兜底；当前配置是 DeepSeek 时会明确提示切换模型，而不是硬失败。
- 成功：`{"text","file_type","length","char_length","truncated"}`；超过 50 000 字符会截断并置 `truncated:true`（**不静默**，调用方据此提示）。
- 失败：`{"error":"…"}`，不带 `status` 字段（历史形状）。

**POST** `/api/upload/pdf-store`

`multipart/form-data` 的 `file` 字段（≤20 MB）。只落盘，不解析。

- 只收 `.pdf` 且必须带 `%PDF-` 签名；文件写入 `data/uploads/<uuid>.pdf`。
- 成功：`{"status":"ok","url":"/uploads/<uuid>.pdf","filename","size"}`。
- 失败：`{"status":"error","message":"…"}`。

**POST** `/api/upload/ingest-local`

将技术调研页上传解析后的本地文献（专利 PDF、期刊/学术论文或技术方案文档）自动识别体裁并收入本地 SQLite 文献库（含 FTS5 全文索引与本地语义向量），返回入库 ID、自动识别体裁、核心检索关键词与详情页链接。

- 请求 JSON：`{"filename": "paper.pdf", "content": "..."}`
- 成功：`{"status":"ok","id":"...","patent_number":"...","title":"...","doc_kind":"...","source":"local_patent|local_paper|local_doc","keywords":[...],"detail_url":"/patent/..."}`。

### AI 分析（非流式 / 流式 / 审计 / 成本）

**POST** `/api/ai/claims`

按本地专利分析权利要求：`{"patent_id":"…"}`。

- 专利不存在或权利要求为空（<10 字符）→ `{"error":"…"}`（HTTP 200）。
- 成功：`{"status":"ok","analysis":"…"}`（AI 原文，未解析成结构）。

**POST** `/api/ai/risk`

侵权风险评估：`{"product_description":"…","patent_ids":["…"]}`，专利 **1–10** 个。

- 描述为空、`patent_ids` 缺失/为空/超过 10：`{"error":"…"}`。
- 一个专利都查不到时，错误里会列出找不到的 ID。
- 成功：`{"status":"ok","analysis":"…"}`。

**POST** `/api/ai/batch-summarize`

批量摘要：`{"patent_ids":["…"]}`，**1–20** 个。

- 成功：`{"status":"ok","summaries":[{"id","patent_number","title","summary"}]}`；单条失败时该条用 `error` 代替 `summary`，不影响其他条。
- 已知限制：批量内部逐条串行调用，成本账本只记最后一次调用的用量，批量总成本会被低估。

**POST** `/api/ai/inventiveness-analysis`

创造性（三步法）分析。`my_patent` 可以是专利 ID/号，也可以是 `{"title","content"}` 文本对象；对比文件放 `references`（旧字段 `reference_ids` 兼容），**1–4** 个。

- 参数不合法：`400` + `{"error":"…"}`（这个端点校验失败走 HTTP 400）。
- 成功：`200` + `{"status":"ok","analysis":"…"}`。

**POST** `/api/ai/office-action-response`

审查意见答复分析（非流式）。

请求键：`my_patent`（文本对象或 ID）、`office_action`（字符串或 `{"content"}`）、`oa_date`（可选，结构化发文日）、`references`（ID 或 `{"type":"text","title","content"}`）、`my_patent_id`（可选，用于缓存）、`force`（可选，跳过缓存）。

- `office_action` 少于 10 字符 → `{"error":"请输入审查意见通知书内容"}`。
- 传入 `oa_date` 时，会把「以此为准」的发文日注入正文头部，避免模型从 OA 正文里抓错日期。
- 三个大字段各有容量上限，**超限报错而不是截断**。
- 缓存：同一 `my_patent_id` + OA 类型 + 深度且 `force != true` 时直接返回 `{"status":"ok","analysis","cached":true,"version":…,"patent_number","patent_title"}`；未命中则重新分析，成功后把非空结果写入历史。
- 参考文献有全文（>500 字）时，自动追加「转述冲突检测」段落。
- AI 返回空白或 <10 字符：`{"error":"AI 返回内容为空或过短…"}`，不会把空串当成功。

**POST** `/api/ai/office-action-response/stream`

同一套入参，返回 `text/event-stream`。

- 事件：默认事件（无 `event:` 名）逐块推送 **JSON 编码**后的文本；`heartbeat` 保活；`meta` 固定为 `{"source":"main_analysis"}`（结构性元数据，不进正文/导出）；`done` 数据为 `[DONE]`；`error` 数据以 `[ERROR]` 开头。
- 主分析流结束但全文为空 → 发 `error`，不静默结束。
- 结束后依次追加「AI 事实核查」与（参考文献足够长时的）「转述冲突检测」，再发 `meta` / `done`；完整文本写入历史。

**POST** `/api/ai/audit-checks`

14 项答复质量审计（纯规则 + 检索匹配，**不调 LLM**）。

请求：`oa_text`（必填）、`documents:[{"id","text"}]`、`known_features:[]`、`key_terms:[]`、`submitted_claims`、`submitted_claim_count`、`golden_output`、`ai_output`、`pdf_text`。

- 缺 `oa_text` → `{"error":"缺少 oa_text / Missing oa_text"}`。
- 成功：`{"status":"ok","results":{…14 项…}}`：`citation_check`、`claim_coverage`、`feature_coverage`、`feature_attribution`、`golden_regression`、`paraphrase_check`、`pre_submission_check`、`prohibition_check`、`search_report`、`strategy_arbitration`、`targeted_claims`、`tech_problem_check`、`whitespace_search`、`extraction_quality`。
- 没给输入的子项返回 `{"skipped":"…"}` 或 `{"status":"available","note":"…"}`，不会假装通过。

**POST** `/api/ai/prohibition-check`

答复文本的禁令自查（纯函数，不出网）：`{"response_text":"…"}`。

- 成功：`{"status":"ok","violations":[{"rule_id","rule_description","violating_text","severity":"fatal|warning"}],"count","summary"}`。
- 缺 `response_text` → `{"error":"缺少 response_text / Missing response_text"}`。

**POST** `/api/ai/check-amendments`

按《专利审查指南》检查修改是否超范围：`original_claims`、`amended_claims`、`office_action`（均字符串）。

- 原始或修改后权利要求为空 → `400` + `{"error":"原始权利要求和修改后权利要求不能为空"}`。
- 成功：`200` + `{"status":"ok","analysis":"…"}`；AI 失败 → `400`。

**GET** `/api/ai/cost`

近 **30 天**成本汇总（固定 30 天，不接受参数）。

```json
{
  "period_days": 30,
  "total_calls": 12,
  "total_input_tokens": 12345,
  "total_output_tokens": 6789,
  "total_cost_cents": 4.5,
  "total_cost_dollars": 0.05,
  "by_model": { "model-name": { "input_tokens": 1, "output_tokens": 2, "cost_cents": 3, "calls": 4 } }
}
```

- 查询失败：`{"error":"Failed to get cost summary: …"}`。

**GET** `/api/ai/cost/records`

最近 **100** 条成本记录：`{"status":"ok","count","records":[{"id","pipeline_run_id","step","model","provider","timestamp","input_tokens","output_tokens","estimated_cost_cents","duration_ms"}]}`。

**POST** `/api/ai/cost/record`

手工写入一条成本记录。请求：`model`、`provider`、`pipeline_run_id`、`step`、`input_tokens`、`output_tokens`、`estimated_cost_cents`、`duration_ms`（缺省依次为 `unknown` / `unknown` / 空串 / `unknown` / 0）。

- 成功：`{"status":"ok","id":…}`；失败：`{"error":"Failed to save cost record: …"}`。

### 创意：内核报告 / 对话快照 / 记忆

**GET** `/api/idea/:id/kernel-report`

取该创意流水线快照里的证据内核报告。

- `status`：`ok`（`kernel_report` + `current_step`）、`no_snapshot`（没跑过分析）、`no_kernel_report`（旧快照或未到 Finalize）、`error`（创意不存在 / 快照解析失败）。
- 这是「报告是否真的产出过」的权威入口；`no_*` 不等于空报告。

**GET** `/api/idea/:id/chat/conversation`

一次取回讨论全量（不分页）：`{"status":"ok","idea":{"id","title","description"},"messages":[{"role","content","created_at"}]}`。创意不存在 → `{"error":"创意不存在"}`。

**GET** `/api/idea/:id/memory`

列出创意记忆：`{"status":"ok","entries":[…],"counts":{"total","by_type"}}`。

**POST** `/api/idea/:id/memory`

手工新增一条记忆。请求：`concept_name`、`content`（必填）、`concept_type`（`domain_concept` / `decision` / `pattern` / `question`，默认 `domain_concept`）、`confidence`（0–1，默认 0.5，越界会被钳制）。

- 成功：`{"status":"ok","id":…}`；缺字段或类型非法：`{"status":"error","message":…}`。
- 手工条目的 `source_step` 记为 `UserManual`，可与流水线自动沉淀的条目区分。

**DELETE** `/api/idea/:id/memory/:entry_id`

删除一条记忆：`{"status":"ok"}` 或 `{"status":"error","message":…}`。删除不存在的条目也返回 `ok`（SQL 影响 0 行不算错）。

### 向量索引回填与 AI 预算硬熔断（v0.9.65）

**GET** `/api/patents/backfill-status`

查询本地专利向量索引（`patents_embedding`，模型 `char-tfidf-v2`）与段落分块索引（`patent_chunks`）的覆盖进度：`{"status":"ok","total_patents","embedded_patents","chunked_patents","remaining","done","progress_percent"}`。

**POST** `/api/patents/backfill-index`

按批次（请求体 `{"batch_size": 100}`，默认 100，上限 200）断点续传回填尚未建立 `char-tfidf-v2` 向量或 `patent_chunks` 的本地存量专利，返回本批处理篇数 `processed`、`chunks_saved` 及最新进度快照。

**GET** `/api/idea/:id/token-usage`

查询指定创意的累计 AI 调用次数与 Token 消耗汇总：`{"status":"ok","idea_id","total_calls","input_tokens","output_tokens","total_tokens","steps":[...],"budget":{...}}`。

**GET** `/api/settings/model-router`

查询四角色表驱动模型路由表实时状态（v0.9.69）：返回 `FastRewrite` / `DeepReasoning` / `VisionMultimodal` / `StrictJsonVerifier` 四类通道的解析模型、就绪态、默认温度与建议超时。

**GET** `/api/settings/ai-budget`

查询当前 AI 调用次数与 Token 硬熔断配置及今日实时用量：`{"status":"ok","daily_max_calls","daily_max_tokens","idea_max_tokens","today_calls","today_input_tokens","today_output_tokens","today_total_tokens"}`。

**POST** `/api/settings/ai-budget`

保存 AI 调用次数与 Token 硬熔断阈值（`0` 表示不限制）：请求体 `{"daily_max_calls": 0, "daily_max_tokens": 0, "idea_max_tokens": 0}`。达到阈值后，13 步推演流水线与 AI 对话接口均会硬阻断并返回可诊断提示。

### T2.5 异步 SSE OCR 与 V-RAG 附图标号核查（v0.9.66）

**POST** `/api/upload/extract/stream`

以 `multipart/form-data`（`file` 字段）上传 PDF/DOCX/TXT/图片，返回 `text/event-stream`：
- `event: progress`：实时推送 `{ stage, page, total_pages, percent, message }`（扫描件 PDF 优先对接 `Umi-OCR` 逐页上报 `page X/Y`）；
- `event: result`：推送 `{ text, file_type, length, char_length, truncated, method, total_pages }`；
- `event: error`：推送含 4 类标准错误码的结构化对象 `{ error_code, error, hint }`（`ERR_PDF_ENCRYPTED` / `ERR_FILE_CORRUPTED` / `ERR_OCR_UNAVAILABLE` / `ERR_FILE_TOO_LARGE`）；
- `event: done`：`[DONE]`。

**GET** `/api/patent/:id/numeral-check`

对指定专利的权利要求与说明书运行静态部件标号提取与一致性核查，返回 `{"status":"ok","patent_id","patent_number","passed","total_numerals","issue_count","summary","parts":[...],"issues":[...]}`，供专利详情页 V-RAG 附图标号 ↔ 正文双向联动渲染。

**POST** `/api/ai/numeral-consistency-check`

对任意交底书/权利要求/附图清单运行静态标号一致性核查。请求体：`{"claims_text": "...", "description_text": "...", "drawing_parts": [{"number":"1","name":"阀体"}]}`（`drawing_parts` 可选）。确定性检出 `FIGURE_OR_LEGEND_ONLY`、`TEXT_ONLY_MISSING_IN_FIGURE`、`NAME_INCONSISTENT_FOR_SAME_NUMERAL` 三类错误。

## 覆盖说明 / Coverage

- `/api` 路由：**132 / 132 条都有说明**（按 path 计；5 条 GET+POST 合并声明的路由在同一节里按方法分别写）。
- 页面/静态路由：**9 条**在[页面路由表](#页面路由--page-routes)中（表格形式，不计入上面的自动统计）。
- 字段级契约（路径参数 / 请求体字段 / 查询参数 / 响应顶层键）由 [`API-CONTRACTS.md`](API-CONTRACTS.md) 自动生成并由 `tests/api_contracts_up_to_date.rs` 守卫；本文只写语义、示例与使用注意。
- 历史分节保留原编号（R23 24 条、R24 19 条、R27 27 条等），方便按提交追溯。
