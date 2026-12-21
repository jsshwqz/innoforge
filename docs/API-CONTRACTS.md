# API 契约（自动生成）

> 本文件由 `scripts/gen_api_contracts.js` 从 `src/common.rs` 的路由声明与处理函数源码生成，**不要手改**。
> `tests/api_contracts_up_to_date.rs` 会用同一脚本的 `--check` 模式比对，代码改了没重跑就红。
> 叙述性说明、示例与业务语义仍写在 [`docs/API.md`](API.md)。

共 **183** 条 `/api` 路由（另有 9 条页面/静态路由，见 [API-ROUTES.md](API-ROUTES.md)）。

## 怎么读

- **路径参数**：取自路由模板里的 `:name`；处理函数用 `Path<T>` 接。
- **请求体 / 查询**：写出类型名；类型能在 `src/` 里找到 `struct` 定义时，下文按字段列出（含 serde 重命名与是否可省略）。
- **任意 JSON**：端点的类型是 `serde_json::Value`，字段没有类型约束。本文件从函数体里**静态抽取**它实际读取的键与返回的顶层键；
  经共享 helper 读取的键可能抽不到——抽不到会写明「未抽取到」，不拿「没写」冒充「没有」。
- **响应**：能确定 `Json<T>` 的写类型；`Response`/`impl IntoResponse` 这类动态响应只标注形态，状态码与正文见源码行。

## 概览

| 维度 | 数量 |
| --- | --- |
| `/api` 路由 | 183 |
| 请求体是具体结构体 | 26 |
| 请求体是任意 JSON | 61 |
| 其中能从函数体抽到请求键 | 60 |
| 响应含可识别 JSON 顶层键 | 155 |
| 引用的请求/查询类型已解析到 struct | 28/28 |
| 处理函数未找到 | 0 |

## 路由契约总表

| # | 方法 | 路径 | 路径参数 | 请求体 | 查询 | 响应 | 处理函数 | 源码 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | GET | `/api/cad/status` | — | — | — | JSON（未抽到顶层键） | `routes::api_cad_status` | `src/routes/cad.rs:41` |
| 2 | POST | `/api/cad/start` | — | — | — | JSON（未抽到顶层键） | `routes::api_cad_start` | `src/routes/cad.rs:45` |
| 3 | POST | `/api/cad/draw` | — | `CadDrawRequest` | — | JSON CadDrawResponse | `routes::api_cad_draw` | `src/routes/cad.rs:49` |
| 4 | GET | `/api/cad/artifacts` | — | — | `CadHistoryQuery` | JSON（§4） | `routes::api_cad_artifacts` | `src/routes/cad.rs:165` |
| 5 | GET | `/api/cad/artifacts/:id/preview` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_cad_preview` | `src/routes/cad.rs:189` |
| 6 | GET | `/api/cad/artifacts/:id/download/:format` | `id`, `format` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_cad_download` | `src/routes/cad.rs:197` |
| 7 | GET | `/api/version` | — | — | — | JSON（§7） | `routes::api_get_version` | `src/routes/settings.rs:62` |
| 8 | GET | `/api/oa/deadline-table` | — | — | — | JSON（§8） | `crate::oa_deadline::deadline_table` | `src/oa_deadline.rs:170` |
| 9 | GET | `/api/oa/compute-deadline` | — | — | — | JSON（§9） | `crate::oa_deadline::compute_deadline_api` | `src/oa_deadline.rs:188` |
| 10 | GET | `/api/settings` | — | — | — | JSON（§10） | `routes::api_get_settings` | `src/routes/settings.rs:83` |
| 11 | POST | `/api/settings/cad` | — | `CadSettingsRequest` | — | JSON（§11） | `routes::api_save_cad_settings` | `src/routes/settings.rs:209` |
| 12 | POST | `/api/settings/search-agent` | — | 任意 JSON（§12） | — | JSON（§12） | `routes::api_save_search_agent_settings` | `src/routes/settings.rs:180` |
| 13 | POST | `/api/settings/serpapi` | — | 任意 JSON（§13） | — | JSON（§13） | `routes::api_save_serpapi` | `src/routes/settings.rs:663` |
| 14 | POST | `/api/settings/ai` | — | 任意 JSON（§14） | — | JSON（§14） | `routes::api_save_ai` | `src/routes/settings.rs:747` |
| 15 | GET / POST | `/api/settings/ai-budget` | — | POST 任意 JSON（§15） | — | JSON（§15） | `routes::api_get_ai_budget`<br>`routes::api_save_ai_budget` | `src/routes/settings.rs:1032`<br>`src/routes/settings.rs:1040` |
| 16 | GET | `/api/settings/model-router` | — | — | — | JSON（§16） | `routes::api_get_model_router` | `src/routes/settings.rs:997` |
| 17 | GET | `/api/settings/serpapi/balance` | — | — | — | JSON（§17） | `routes::api_serpapi_balance` | `src/routes/settings.rs:1082` |
| 18 | POST | `/api/settings/epo/test` | — | 任意 JSON（§18） | — | JSON（§18） | `routes::api_test_epo_credentials` | `src/routes/settings.rs:512` |
| 19 | GET | `/api/chat/:session_key` | `session_key` | — | `ChatPagination` | JSON（§19） | `routes::api_chat_get_messages` | `src/routes/chat.rs:21` |
| 20 | POST | `/api/chat/:session_key/save` | `session_key` | 任意 JSON（§20） | — | JSON（§20） | `routes::api_chat_save_message` | `src/routes/chat.rs:53` |
| 21 | POST | `/api/chat/:session_key/delete` | `session_key` | — | — | JSON（§21） | `routes::api_chat_delete_messages` | `src/routes/chat.rs:90` |
| 22 | POST | `/api/search` | — | `SearchRequest` | — | JSON SearchResult | `routes::api_search` | `src/routes/search.rs:427` |
| 23 | POST | `/api/search/stats` | — | `SearchRequest` | — | JSON（§23） | `routes::api_search_stats` | `src/routes/search.rs:3326` |
| 24 | POST | `/api/search/export` | — | `SearchRequest` | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_export_csv` | `src/routes/search.rs:3399` |
| 25 | POST | `/api/search/export/xlsx` | — | `SearchRequest` | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_export_xlsx` | `src/routes/search.rs:3464` |
| 26 | POST | `/api/search/online` | — | `SearchRequest` | — | JSON（§26） | `routes::api_search_online` | `src/routes/search.rs:736` |
| 27 | POST | `/api/search/source` | — | 任意 JSON（§27） | — | JSON（§27） | `routes::api_search_single_source` | `src/routes/search.rs:2142` |
| 28 | POST | `/api/search/omni` | — | 任意 JSON（§28） | — | JSON（§28） | `routes::api_search_omni` | `src/routes/search.rs:2658` |
| 29 | POST | `/api/search/vector` | — | 任意 JSON（§29） | — | JSON（§29） | `routes::api_search_vector` | `src/routes/search.rs:1659` |
| 30 | POST | `/api/search/expand-citations` | — | 任意 JSON（§30） | — | JSON（§30） | `routes::api_search_expand_citations` | `src/routes/search.rs:4051` |
| 31 | POST | `/api/search/analyze` | — | 任意 JSON（§31） | — | JSON（§31） | `routes::api_ai_analyze_results` | `src/routes/ai.rs:939` |
| 32 | POST | `/api/patent/fetch` | — | `FetchPatentRequest` | — | JSON（§32） | `routes::api_fetch_patent` | `src/routes/patent.rs:18` |
| 33 | GET | `/api/patent/enrich/:id` | `id` | — | — | JSON（§33） | `routes::api_enrich_patent` | `src/routes/patent.rs:42` |
| 34 | GET | `/api/patent/enrich-free/:id` | `id` | — | — | JSON（§34） | `routes::api_enrich_patent_free` | `src/routes/patent.rs:322` |
| 35 | POST | `/api/patent/:id/extract-pdf-drawings` | `id` | — | — | JSON（§35） | `routes::api_extract_patent_pdf_drawings` | `src/routes/patent.rs:367` |
| 36 | GET | `/api/patents/backfill-status` | — | — | — | JSON（§36） | `routes::api_patents_backfill_status` | `src/routes/patent.rs:446` |
| 37 | POST | `/api/patents/backfill-index` | — | — | — | JSON（§37） | `routes::api_patents_backfill_index` | `src/routes/patent.rs:466` |
| 38 | GET | `/api/patent/pdf/:id` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_patent_pdf` | `src/routes/patent.rs:1326` |
| 39 | POST | `/api/patent/pdf/extract-text` | — | — | — | JSON（§39） | `routes::api_patent_pdf_extract_text` | `src/routes/upload.rs:3282` |
| 40 | GET | `/api/patent/image-proxy` | — | — | 任意键值对（§40） | HTTP 响应（动态，状态码/正文见源码） | `routes::api_patent_image_proxy` | `src/routes/patent.rs:1684` |
| 41 | GET | `/api/patent/lookup/:number` | `number` | — | 任意键值对（§41） | JSON（§41） | `routes::api_patent_lookup` | `src/routes/patent.rs:635` |
| 42 | POST | `/api/patent/lookup-or-fetch` | — | 任意 JSON（§42） | — | JSON（§42） | `routes::api_patent_lookup_and_fetch` | `src/routes/patent.rs:832` |
| 43 | POST | `/api/patent/resolve-chinese-titles` | — | `ResolveTitlesRequest` | — | JSON（§43） | `routes::api_resolve_chinese_titles` | `src/routes/patent.rs:731` |
| 44 | GET | `/api/patent/similar/:id` | `id` | — | — | JSON（§44） | `routes::api_recommend_similar` | `src/routes/patent.rs:1111` |
| 45 | GET / POST / PATCH | `/api/patent/:id/legal-status` | `id` | `UpdateLegalStatusRequest` | — | JSON（§45） | `routes::api_patent_legal_status`<br>`routes::api_update_patent_legal_status`<br>`routes::api_update_patent_legal_status` | `src/routes/patent.rs:1835`<br>`src/routes/patent.rs:1932`<br>`src/routes/patent.rs:1932` |
| 46 | GET | `/api/patent/:id/citation-graph` | `id` | — | — | JSON（§46） | `routes::api_patent_citation_graph` | `src/routes/patent.rs:1984` |
| 47 | POST | `/api/ai/chat` | — | `AiChatRequest` | — | JSON AiResponse | `routes::api_ai_chat` | `src/routes/ai.rs:490` |
| 48 | POST | `/api/ai/chat/stream` | — | `AiChatRequest` | — | SSE 事件流（text/event-stream） | `routes::api_ai_chat_stream` | `src/routes/ai.rs:369` |
| 49 | POST | `/api/ai/chat/conclusions` | — | 任意 JSON（§49） | — | JSON（§49） | `routes::api_ai_chat_conclusions` | `src/routes/ai.rs:676` |
| 50 | GET | `/api/auth/google/url` | — | — | — | JSON（§50） | `routes::api_google_auth_url` | `src/routes/auth.rs:433` |
| 51 | GET | `/api/auth/google/callback` | — | — | — | axum::response::Html<&'static str> | `routes::api_google_callback` | `src/routes/auth.rs:454` |
| 52 | POST | `/api/auth/google/exchange` | — | — | — | JSON（§52） | `routes::api_google_exchange_handler` | `src/routes/auth.rs:499` |
| 53 | GET | `/api/auth/google/status` | — | — | — | JSON（§53） | `routes::api_google_oauth_status` | `src/routes/auth.rs:608` |
| 54 | GET | `/api/auth/gcloud/status` | — | — | — | JSON（§54） | `routes::api_gcloud_status` | `src/routes/auth.rs:95` |
| 55 | POST | `/api/auth/gcloud/login` | — | — | — | JSON（§55） | `routes::api_gcloud_login` | `src/routes/auth.rs:151` |
| 56 | POST | `/api/ai/summarize` | — | `FetchPatentRequest` | — | JSON AiResponse | `routes::api_ai_summarize` | `src/routes/ai.rs:766` |
| 57 | POST | `/api/ai/compare` | — | 任意 JSON（§57） | — | JSON AiResponse | `routes::api_ai_compare` | `src/routes/ai.rs:857` |
| 58 | POST | `/api/ai/claims` | — | 任意 JSON（§58） | — | JSON（§58） | `routes::api_ai_claims_analysis` | `src/routes/ai.rs:1076` |
| 59 | POST | `/api/ai/risk` | — | 任意 JSON（§59） | — | JSON（§59） | `routes::api_ai_risk_assessment` | `src/routes/ai.rs:1112` |
| 60 | POST | `/api/ai/compare-matrix` | — | 任意 JSON（§60） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_compare_matrix` | `src/routes/ai.rs:1197` |
| 61 | POST | `/api/ai/batch-summarize` | — | 任意 JSON（§61） | — | JSON（§61） | `routes::api_ai_batch_summarize` | `src/routes/ai.rs:1311` |
| 62 | POST | `/api/ai/inventiveness-analysis` | — | 任意 JSON（§62） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_inventiveness_analysis` | `src/routes/ai.rs:1490` |
| 63 | POST | `/api/ai/office-action-response` | — | 任意 JSON（§63） | — | JSON（§63） | `routes::api_ai_office_action_response` | `src/routes/oa_core.rs:73` |
| 64 | POST | `/api/ai/office-action-response/stream` | — | 任意 JSON（§64） | — | SSE 事件流（text/event-stream） | `routes::api_ai_office_action_response_stream` | `src/routes/oa_core.rs:342` |
| 65 | POST | `/api/ai/oa-generate-response-letter` | — | 任意 JSON（§65） | — | SSE 事件流（text/event-stream） | `routes::api_ai_oa_generate_response_letter` | `src/routes/oa_core.rs:665` |
| 66 | POST | `/api/ai/oa-discuss` | — | 任意 JSON（§66） | — | SSE 事件流（text/event-stream） | `routes::api_ai_oa_discuss` | `src/routes/oa_core.rs:1103` |
| 67 | POST | `/api/ai/oa-fetch-refs` | — | 任意 JSON（§67） | — | JSON（§67） | `routes::api_ai_oa_fetch_refs` | `src/routes/oa_assist.rs:6` |
| 68 | POST | `/api/ai/oa-panel` | — | 任意 JSON（§68） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_oa_panel` | `src/routes/oa_assist.rs:127` |
| 69 | POST | `/api/ai/oa-history-compare` | — | 任意 JSON（§69） | — | JSON（§69） | `routes::api_ai_oa_history_compare` | `src/routes/oa_assist.rs:308` |
| 70 | POST | `/api/ai/oa-examiner-preview` | — | 任意 JSON（§70） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_oa_examiner_preview` | `src/routes/oa_assist.rs:376` |
| 71 | POST | `/api/ai/oa-defense-analysis` | — | 任意 JSON（§71） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_oa_defense_analysis` | `src/routes/oa_assist.rs:423` |
| 72 | POST | `/api/ai/oa-strategy-recommend` | — | 任意 JSON（§72） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_oa_strategy_recommend` | `src/routes/oa_assist.rs:478` |
| 73 | POST | `/api/ai/oa-quality-score` | — | 任意 JSON（§73） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_oa_quality_score` | `src/routes/oa_assist.rs:516` |
| 74 | POST | `/api/ai/audit-checks` | — | 任意 JSON（§74） | — | JSON（§74） | `routes::api_ai_audit_checks` | `src/routes/audit.rs:17` |
| 75 | POST | `/api/ai/prohibition-check` | — | 任意 JSON（§75） | — | JSON（§75） | `routes::api_ai_prohibition_check` | `src/routes/audit.rs:289` |
| 76 | POST | `/api/ai/oa-claim-simulate` | — | 任意 JSON（§76） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_oa_claim_simulate` | `src/routes/oa_assist.rs:677` |
| 77 | POST | `/api/ai/oa-collect-evidence` | — | 任意 JSON（§77） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_oa_collect_evidence` | `src/routes/oa_assist.rs:850` |
| 78 | POST | `/api/ai/oa-adversarial` | — | 任意 JSON（§78） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_oa_adversarial` | `src/routes/oa_assist.rs:922` |
| 79 | POST | `/api/ai/vision-figure-check` | — | 任意 JSON（§79） | — | (StatusCode, Json<serde_json::Value>) | `routes::api_ai_vision_figure_check` | `src/routes/oa_assist.rs:1023` |
| 80 | POST | `/api/ai/oa-feature-matrix` | — | 任意 JSON（§80） | — | (StatusCode, Json<serde_json::Value>) | `routes::api_ai_oa_feature_matrix` | `src/routes/oa_assist.rs:1101` |
| 81 | GET | `/api/oa/history/all` | — | — | — | JSON（§81） | `routes::api_oa_history_all` | `src/routes/oa_core.rs:1469` |
| 82 | GET | `/api/oa/history/:patent_number` | `patent_number` | — | — | JSON（§82） | `routes::api_oa_history` | `src/routes/oa_core.rs:1458` |
| 83 | GET | `/api/oa/history/detail/:id` | `id` | — | — | JSON（§83） | `routes::api_oa_history_detail` | `src/routes/oa_core.rs:1480` |
| 84 | POST | `/api/oa/history/:id/delete` | `id` | — | — | JSON（§84） | `routes::api_oa_history_delete` | `src/routes/oa_core.rs:1632` |
| 85 | GET | `/api/oa/history/:patent_number/diff` | `patent_number` | — | — | JSON（§85） | `routes::api_oa_history_diff` | `src/routes/oa_diff.rs:21` |
| 86 | GET | `/api/oa/discussions/:patent_number` | `patent_number` | — | — | JSON（§86） | `routes::api_oa_discussion_list` | `src/routes/oa_core.rs:1536` |
| 87 | GET | `/api/oa/discussions/:patent_number/:discussion_id` | `patent_number`, `discussion_id` | — | — | JSON（§87） | `routes::api_oa_discussion_get` | `src/routes/oa_core.rs:1547` |
| 88 | POST | `/api/oa/discussions/import` | — | 任意 JSON（§88） | — | JSON（§88） | `routes::api_oa_discussion_import` | `src/routes/oa_core.rs:1569` |
| 89 | POST | `/api/oa/export-docx` | — | 任意 JSON（§89） | — | JSON（§89） | `routes::api_oa_export_docx` | `src/routes/oa_core.rs:1749` |
| 90 | POST | `/api/export/docx` | — | 任意 JSON（§90） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_export_markdown_docx` | `src/routes/oa_export.rs:789` |
| 91 | GET / POST | `/api/oa/:case_id/export/docx` | `case_id` | `OaDocxQuery` | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_oa_case_export_docx`<br>`routes::api_oa_case_export_docx_post` | `src/routes/oa_export.rs:952`<br>`src/routes/oa_export.rs:961` |
| 92 | POST | `/api/oa/export` | — | 任意 JSON | — | HTTP 响应（动态，状态码/正文见源码） | `routes::oa_export::api_oa_export_post` | `src/routes/oa_export.rs:314` |
| 93 | GET | `/api/oa/export/:filename` | `filename` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::oa_export::api_oa_export_get` | `src/routes/oa_export.rs:331` |
| 94 | GET | `/api/oa/rounds/:patent_id` | `patent_id` | — | — | JSON（§94） | `routes::api_oa_rounds_get` | `src/routes/oa_rounds.rs:15` |
| 95 | GET | `/api/oa/:case_id/rounds/diff` | `case_id` | — | — | JSON（§95） | `routes::api_oa_rounds_diff` | `src/routes/oa_rounds.rs:308` |
| 96 | POST | `/api/oa/rounds` | — | 任意 JSON（§96） | — | JSON（§96） | `routes::api_oa_rounds_create` | `src/routes/oa_rounds.rs:41` |
| 97 | PUT | `/api/oa/rounds/update/:id` | `id` | 任意 JSON（§97） | — | JSON（§97） | `routes::api_oa_rounds_update` | `src/routes/oa_rounds.rs:156` |
| 98 | GET | `/api/oa/timeline/:patent_id` | `patent_id` | — | — | JSON（§98） | `routes::api_oa_timeline` | `src/routes/oa_rounds.rs:231` |
| 99 | POST | `/api/ai/check-amendments` | — | 任意 JSON（§99） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_check_amendments` | `src/routes/oa_core.rs:1643` |
| 100 | POST | `/api/ai/threat-assessment` | — | 任意 JSON（§100） | — | JSON（§100） | `routes::api_ai_threat_assessment` | `src/routes/oa_core.rs:1680` |
| 101 | POST | `/api/ai/claim-chart` | — | 任意 JSON（§101） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_ai_claim_chart` | `src/routes/oa_core.rs:1711` |
| 102 | GET | `/api/ai/cost` | — | — | — | JSON（§102） | `routes::api_ai_cost_summary` | `src/routes/oa_core.rs:1786` |
| 103 | GET | `/api/ai/cost/records` | — | — | — | JSON（§103） | `routes::api_ai_cost_records` | `src/routes/oa_core.rs:1797` |
| 104 | POST | `/api/ai/cost/record` | — | 任意 JSON（§104） | — | JSON（§104） | `routes::api_ai_cost_save` | `src/routes/oa_core.rs:1812` |
| 105 | POST | `/api/idea/submit` | — | `IdeaSubmitRequest` | — | JSON（§105） | `routes::api_idea_submit` | `src/routes/idea.rs:176` |
| 106 | POST | `/api/idea/decompose` | — | 任意 JSON（§106） | — | JSON（§106） | `routes::api_idea_decompose` | `src/routes/idea_reports.rs:1088` |
| 107 | POST | `/api/idea/analyze` | — | 任意 JSON（§107） | — | JSON（§107） | `routes::api_idea_analyze` | `src/routes/idea.rs:230` |
| 108 | POST | `/api/idea/pipeline` | — | 任意 JSON（§108） | — | JSON（§108） | `routes::api_idea_pipeline` | `src/routes/idea.rs:1213` |
| 109 | POST | `/api/ideas/batch-compare` | — | 任意 JSON（§109） | — | JSON（§109） | `routes::api_ideas_batch_compare` | `src/routes/idea_reports.rs:654` |
| 110 | GET | `/api/idea/list` | — | — | — | JSON（§110） | `routes::api_idea_list` | `src/routes/idea.rs:432` |
| 111 | GET | `/api/idea/:id` | `id` | — | — | JSON（§111） | `routes::api_idea_get` | `src/routes/idea.rs:389` |
| 112 | POST | `/api/idea/:id/delete` | `id` | — | — | JSON（§112） | `routes::api_idea_delete` | `src/routes/idea.rs:447` |
| 113 | GET | `/api/idea/:id/progress` | `id` | — | — | SSE 事件流（text/event-stream） | `routes::api_idea_progress` | `src/routes/idea.rs:1544` |
| 114 | POST | `/api/idea/:id/resume` | `id` | — | — | JSON（§114） | `routes::api_idea_resume` | `src/routes/idea.rs:1412` |
| 115 | GET / POST | `/api/idea/:id/research-state` | `id` | `ResearchStateUpdateRequest` | — | JSON（§115） | `routes::api_idea_research_state`<br>`routes::api_idea_research_state_update` | `src/routes/idea_ops.rs:11`<br>`src/routes/idea_ops.rs:30` |
| 116 | POST | `/api/idea/:id/redirect` | `id` | `RedirectRequest` | — | JSON（§116） | `routes::api_idea_redirect` | `src/routes/idea_ops.rs:51` |
| 117 | GET | `/api/idea/:id/report` | `id` | — | 任意键值对（§117） | JSON（§117） | `routes::api_idea_report` | `src/routes/idea_reports.rs:8` |
| 118 | GET | `/api/idea/:id/report.html` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_report_html` | `src/routes/idea_reports.rs:218` |
| 119 | GET | `/api/ai/models` | — | — | 任意键值对（§119） | JSON（§119） | `routes::list_ai_models` | `src/routes/idea_ops.rs:906` |
| 120 | POST | `/api/idea/:id/chat` | `id` | `IdeaChatRequest` | — | JSON（§120） | `routes::api_idea_chat` | `src/routes/idea.rs:612` |
| 121 | GET | `/api/idea/:id/evidence` | `id` | — | — | JSON（§121） | `routes::api_idea_evidence` | `src/routes/idea.rs:482` |
| 122 | GET | `/api/idea/:id/kernel-report` | `id` | — | — | JSON（§122） | `routes::api_idea_kernel_report` | `src/routes/idea.rs:501` |
| 123 | GET | `/api/idea/:id/messages` | `id` | — | — | JSON（§123） | `routes::api_idea_messages` | `src/routes/idea.rs:1104` |
| 124 | GET | `/api/idea/:id/token-usage` | `id` | — | — | JSON（§124） | `routes::api_idea_token_usage` | `src/routes/idea.rs:1091` |
| 125 | GET | `/api/idea/:id/chat/conclusions` | `id` | — | — | JSON（§125） | `routes::api_idea_chat_conclusions` | `src/routes/idea_reports.rs:529` |
| 126 | GET | `/api/idea/:id/chat/conversation` | `id` | — | — | JSON（§126） | `routes::api_idea_chat_conversation` | `src/routes/idea_reports.rs:508` |
| 127 | POST | `/api/idea/:id/summarize` | `id` | — | — | JSON（§127） | `routes::api_idea_summarize_discussion` | `src/routes/idea_reports.rs:597` |
| 128 | GET / POST | `/api/ideas/:id/feature-cards` | `id` | `CreateFeatureCardRequest` | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_get_feature_cards`<br>`routes::api_create_feature_card` | `src/routes/feature_cards.rs:16`<br>`src/routes/feature_cards.rs:50` |
| 129 | POST | `/api/ideas/:id/feature-cards/generate` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_generate_feature_cards` | `src/routes/feature_cards.rs:727` |
| 130 | GET | `/api/ideas/:id/delivery-pack/xlsx` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_delivery_pack_xlsx` | `src/routes/idea_reports.rs:1639` |
| 131 | POST | `/api/ideas/:id/control-prototype` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_control_prototype` | `src/routes/idea_reports.rs:1690` |
| 132 | POST | `/api/ideas/:id/fto-scan` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_fto_scan` | `src/routes/idea_reports.rs:1730` |
| 133 | POST | `/api/ideas/:id/fto/adopt-design-around` | `id` | 任意 JSON（§133） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_fto_adopt_design_around` | `src/routes/idea_reports.rs:1810` |
| 134 | GET / POST | `/api/ideas/:id/experiments` | `id` | POST 任意 JSON（§134） | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_experiments_list`<br>`routes::api_idea_experiments_create` | `src/routes/experiments.rs:170`<br>`src/routes/experiments.rs:59` |
| 135 | DELETE | `/api/ideas/:id/experiments/:exp_id` | `id`, `exp_id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_experiments_delete` | `src/routes/experiments.rs:200` |
| 136 | GET | `/api/ideas/:id/experiments/:exp_id/svg` | `id`, `exp_id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_experiments_svg` | `src/routes/experiments.rs:228` |
| 137 | GET | `/api/ideas/:id/archive/zip` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_archive_zip` | `src/routes/idea_reports.rs:2129` |
| 138 | GET | `/api/ideas/:id/paper/latex-bundle` | `id` | — | `LatexBundleQuery` | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_paper_latex_bundle` | `src/routes/idea_reports.rs:2619` |
| 139 | GET | `/api/ideas/:id/paper/docx` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_paper_docx` | `src/routes/idea_reports.rs:2658` |
| 140 | GET | `/api/feature-cards/diff` | — | — | `FeatureCardDiffQuery` | HTTP 响应（动态，状态码/正文见源码） | `routes::api_feature_card_diff` | `src/routes/feature_cards.rs:132` |
| 141 | PUT | `/api/ideas/:id/claims` | `id` | `ReplaceClaimsRequest` | — | impl axum::response::IntoResponse | `routes::api_idea_claims_replace` | `src/routes/idea_ops.rs:261` |
| 142 | POST | `/api/ideas/:id/claims/validate` | `id` | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_idea_claims_validate` | `src/routes/idea_ops.rs:617` |
| 143 | GET / POST | `/api/idea/:id/claim-tree` | `id` | `UpsertClaimNodeRequest` | — | JSON（§143） | `routes::api_idea_claim_tree`<br>`routes::api_idea_claim_node_upsert` | `src/routes/idea_ops.rs:164`<br>`src/routes/idea_ops.rs:457` |
| 144 | DELETE | `/api/idea/:id/claim-tree/:claim_id` | `id`, `claim_id` | — | — | impl axum::response::IntoResponse | `routes::api_idea_claim_node_delete` | `src/routes/idea_ops.rs:572` |
| 145 | POST | `/api/idea/:id/iterate` | `id` | — | — | JSON（§145） | `routes::api_idea_iterate` | `src/routes/idea_reports.rs:754` |
| 146 | GET | `/api/idea/:id/checkpoints` | `id` | — | — | JSON（§146） | `routes::api_idea_checkpoints` | `src/routes/idea_reports.rs:872` |
| 147 | POST | `/api/idea/:id/checkpoint/rollback` | `id` | 任意 JSON（§147） | — | JSON（§147） | `routes::api_idea_checkpoint_rollback` | `src/routes/idea_reports.rs:920` |
| 148 | GET | `/api/idea/:id/versions` | `id` | — | — | JSON（§148） | `routes::api_idea_versions` | `src/routes/idea_ops.rs:722` |
| 149 | GET | `/api/idea/:id/branches` | `id` | — | — | JSON（§149） | `routes::api_idea_branches` | `src/routes/idea_ops.rs:747` |
| 150 | GET | `/api/idea/:id/findings` | `id` | — | — | JSON（§150） | `routes::api_idea_findings` | `src/routes/idea_ops.rs:758` |
| 151 | GET / POST | `/api/idea/:id/memory` | `id` | POST 任意 JSON（§151） | — | JSON（§151） | `routes::api_idea_memory`<br>`routes::api_idea_memory_add` | `src/routes/idea_ops.rs:769`<br>`src/routes/idea_ops.rs:790` |
| 152 | DELETE | `/api/idea/:id/memory/:entry_id` | `id`, `entry_id` | — | — | JSON（§152） | `routes::api_idea_memory_delete` | `src/routes/idea_ops.rs:848` |
| 153 | GET | `/api/ipc/tree` | — | — | — | JSON（§153） | `routes::api_ipc_tree` | `src/routes/ipc.rs:340` |
| 154 | GET | `/api/ipc/:code/patents` | `code` | — | — | JSON（§154） | `routes::api_ipc_patents` | `src/routes/ipc.rs:350` |
| 155 | POST | `/api/patents/import` | — | `ImportRequest` | — | JSON（§155） | `routes::api_import_patents` | `src/routes/settings.rs:1145` |
| 156 | POST | `/api/patents/import-table` | — | — | — | JSON（§156） | `routes::api_import_patent_table` | `src/routes/patent_import.rs:1464` |
| 157 | GET / POST | `/api/patents/sync-folder` | — | `SyncFolderRequest` | — | JSON（§157） | `routes::api_get_patent_sync_folder`<br>`routes::api_sync_patent_folder` | `src/routes/patent_import.rs:3479`<br>`src/routes/patent_import.rs:3682` |
| 158 | GET | `/api/patents/sync-folder/progress` | — | — | — | JSON（§158） | `routes::api_get_patent_sync_progress` | `src/routes/patent_import.rs:3586` |
| 159 | POST | `/api/patents/sync-folder/cancel` | — | — | — | JSON（§159） | `routes::api_cancel_patent_sync` | `src/routes/patent_import.rs:3594` |
| 160 | GET / POST | `/api/patents/remote-sync` | — | `RemoteSyncRequest` | — | JSON（§160） | `routes::api_get_patent_remote_sync`<br>`routes::api_patent_remote_sync` | `src/routes/patent_remote_sync.rs:1856`<br>`src/routes/patent_remote_sync.rs:1938` |
| 161 | GET | `/api/patents/remote-sync/progress` | — | — | — | JSON（§161） | `routes::api_get_patent_remote_sync_progress` | `src/routes/patent_remote_sync.rs:1914` |
| 162 | POST | `/api/patents/remote-sync/cancel` | — | — | — | JSON（§162） | `routes::api_cancel_patent_remote_sync` | `src/routes/patent_remote_sync.rs:1922` |
| 163 | POST | `/api/patents/cnipa-query` | — | `CnipaQueryRequest` | — | JSON CnipaQueryResponse | `routes::api_build_cnipa_query` | `src/routes/cnipa_companion.rs:484` |
| 164 | POST | `/api/patents/clip` | — | `ClipPatentsRequest` | — | JSON（§164） | `routes::api_clip_patents` | `src/routes/cnipa_companion.rs:708` |
| 165 | GET | `/api/patents/cnipa-clipper.zip` | — | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_download_cnipa_clipper_zip` | `src/routes/cnipa_companion.rs:943` |
| 166 | POST | `/api/backup/export` | — | — | — | HTTP 响应（动态，状态码/正文见源码） | `routes::api_backup_export` | `src/routes/settings.rs:1999` |
| 167 | POST | `/api/backup/check` | — | 任意 JSON（§167） | — | JSON（§167） | `routes::api_backup_check` | `src/routes/settings.rs:2072` |
| 168 | GET / POST | `/api/collections` | — | POST 任意 JSON（§168） | — | JSON（§168） | `routes::api_list_collections`<br>`routes::api_create_collection` | `src/routes/collections.rs:36`<br>`src/routes/collections.rs:8` |
| 169 | DELETE | `/api/collections/:id` | `id` | — | — | JSON（§169） | `routes::api_delete_collection` | `src/routes/collections.rs:59` |
| 170 | GET | `/api/collections/:id/patents` | `id` | — | — | JSON（§170） | `routes::api_get_collection_patents` | `src/routes/collections.rs:116` |
| 171 | POST | `/api/collections/:id/add` | `id` | 任意 JSON（§171） | — | JSON（§171） | `routes::api_add_to_collection` | `src/routes/collections.rs:71` |
| 172 | DELETE | `/api/collections/:id/remove/:patent_id` | `id`, `patent_id` | — | — | JSON（§172） | `routes::api_remove_from_collection` | `src/routes/collections.rs:102` |
| 173 | GET / POST | `/api/patents/:id/tags` | `id` | POST 任意 JSON（§173） | — | JSON（§173） | `routes::api_get_patent_tags`<br>`routes::api_add_tag` | `src/routes/collections.rs:158`<br>`src/routes/collections.rs:128` |
| 174 | DELETE | `/api/patents/:id/tags/:tag` | `id`, `tag` | — | — | JSON（§174） | `routes::api_remove_tag` | `src/routes/collections.rs:146` |
| 175 | GET | `/api/patents/:id/collections` | `id` | — | — | JSON（§175） | `routes::api_get_patent_collections` | `src/routes/collections.rs:185` |
| 176 | GET | `/api/tags` | — | — | — | JSON（§176） | `routes::api_list_all_tags` | `src/routes/collections.rs:170` |
| 177 | POST | `/api/upload/compare` | — | — | — | JSON（§177） | `routes::api_upload_compare` | `src/routes/upload.rs:355` |
| 178 | POST | `/api/upload/ingest-local` | — | 任意 JSON（§178） | — | JSON（§178） | `routes::api_upload_ingest_local` | `src/routes/upload.rs:817` |
| 179 | POST | `/api/upload/extract` | — | — | — | JSON（§179） | `routes::api_upload_extract` | `src/routes/upload.rs:1221` |
| 180 | POST | `/api/upload/extract/stream` | — | — | — | SSE 事件流（text/event-stream） | `routes::api_upload_extract_stream` | `src/routes/upload.rs:1442` |
| 181 | POST | `/api/upload/pdf-store` | — | — | — | JSON（§181） | `routes::api_upload_pdf_store` | `src/routes/upload.rs:290` |
| 182 | GET | `/api/patent/:id/numeral-check` | `id` | — | — | JSON（§182） | `routes::api_patent_numeral_check` | `src/routes/patent.rs:495` |
| 183 | POST | `/api/ai/numeral-consistency-check` | — | 任意 JSON（§183） | — | JSON（§183） | `routes::api_ai_numeral_consistency_check` | `src/routes/patent.rs:544` |

## 请求 / 查询类型字段

### `AiChatRequest`（请求体；定义于 `src/types/chat.rs:11`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `message` | `String` | 否 |
| `patent_id` | `Option<String>` | 是 |
| `history` | `Vec<(String, String)>` | 是 |
| `web_search` | `bool` | 是 |
| `images` | `Vec<String>` | 是 |
| `system_prompt` | `Option<String>` | 是 |
| `preset_mode` | `bool` | 是 |
| `discussion_context` | `Option<String>` | 是 |

使用该类型的端点：`/api/ai/chat`、`/api/ai/chat/stream`

### `AiResponse`（响应；定义于 `src/types/chat.rs:90`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `content` | `String` | 否 |

使用该类型的端点：`/api/ai/chat`、`/api/ai/summarize`、`/api/ai/compare`

### `CadDrawRequest`（请求体；定义于 `src/patent.rs:77`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `context_kind` | `CadContextKind` | 否 |
| `context_id` | `String` | 否 |
| `prompt` | `String` | 否 |
| `conversation_context` | `String` | 是 |
| `parent_artifact_id` | `Option<String>` | 是 |

使用该类型的端点：`/api/cad/draw`

### `CadDrawResponse`（响应；定义于 `src/patent.rs:102`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `artifact` | `CadArtifact` | 否 |
| `warnings` | `Vec<String>` | 是 |

使用该类型的端点：`/api/cad/draw`

### `CadHistoryQuery`（查询；定义于 `src/routes/cad.rs:29`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `context_kind` | `CadContextKind` | 否 |
| `context_id` | `String` | 否 |

使用该类型的端点：`/api/cad/artifacts`

### `CadSettingsRequest`（请求体；定义于 `src/routes/settings.rs:8`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `workspace` | `String` | 否 |
| `auto_start` | `bool` | 否 |

使用该类型的端点：`/api/settings/cad`

### `ChatPagination`（查询；定义于 `src/routes/chat.rs:15`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `limit` | `Option<usize>` | 是 |
| `offset` | `Option<usize>` | 是 |

使用该类型的端点：`/api/chat/:session_key`

### `ClipPatentsRequest`（请求体；定义于 `src/routes/cnipa_companion.rs:114`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `patents` | `Vec<ClippedPatentInput>` | 是 |
| `collection_id` | `Option<String>` | 是 |
| `tags` | `Option<Vec<String>>` | 是 |

使用该类型的端点：`/api/patents/clip`

### `CnipaQueryRequest`（请求体；定义于 `src/routes/cnipa_companion.rs:33`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `query` | `String` | 是 |
| `search_type` | `Option<String>` | 是 |
| `ipc` | `Option<String>` | 是 |
| `applicant` | `Option<String>` | 是 |
| `inventor` | `Option<String>` | 是 |
| `date_from` | `Option<String>` | 是 |
| `date_to` | `Option<String>` | 是 |
| `country` | `Option<String>` | 是 |

使用该类型的端点：`/api/patents/cnipa-query`

### `CnipaQueryResponse`（响应；定义于 `src/routes/cnipa_companion.rs:60`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `status` | `String` | 否 |
| `pss_expression` | `String` | 否 |
| `cnipa_cn_expression` | `String` | 否 |
| `epub_keyword` | `String` | 否 |
| `terms` | `Vec<String>` | 否 |
| `ipc_codes` | `Vec<String>` | 否 |
| `urls` | `CnipaUrls` | 否 |
| `tips` | `Vec<String>` | 否 |

使用该类型的端点：`/api/patents/cnipa-query`

### `CreateFeatureCardRequest`（请求体；定义于 `src/types/idea.rs:135`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `title` | `String` | 否 |
| `description` | `String` | 是 |
| `novelty_score` | `Option<f64>` | 是 |
| `technical_problem` | `String` | 是 |
| `core_structure` | `String` | 是 |
| `key_relations` | `String` | 是 |
| `process_steps` | `String` | 是 |
| `application_scenarios` | `String` | 是 |

使用该类型的端点：`/api/ideas/:id/feature-cards`

### `FeatureCardDiffQuery`（查询；定义于 `src/routes/feature_cards.rs:120`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `a` | `Option<String>` | 是 |
| `b` | `Option<String>` | 是 |
| `semantic` | `Option<bool>` | 是 |

使用该类型的端点：`/api/feature-cards/diff`

### `FetchPatentRequest`（请求体；定义于 `src/types/patent.rs:283`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `patent_number` | `String` | 否 |
| `source` | `Option<String>` | 是 |

使用该类型的端点：`/api/patent/fetch`、`/api/ai/summarize`

### `IdeaChatRequest`（请求体；定义于 `src/types/idea.rs:40`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `message` | `String` | 否 |
| `depth` | `String` | 是 |
| `images` | `Vec<String>` | 是 |
| `attachments` | `Vec<TextAttachment>` | 是 |

使用该类型的端点：`/api/idea/:id/chat`

### `IdeaSubmitRequest`（请求体；定义于 `src/types/idea.rs:26`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `title` | `String` | 否 |
| `description` | `String` | 否 |
| `input_type` | `String` | 是 |

使用该类型的端点：`/api/idea/submit`

### `ImportRequest`（请求体；定义于 `src/types/patent.rs:289`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `patents` | `Vec<Patent>` | 否 |

使用该类型的端点：`/api/patents/import`

### `LatexBundleQuery`（查询；定义于 `src/routes/idea_reports.rs:2613`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `template` | `Option<String>` | 是 |

使用该类型的端点：`/api/ideas/:id/paper/latex-bundle`

### `OaDocxQuery`（请求体；定义于 `src/routes/oa_export.rs:777`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `old_claims` | `String` | 是 |
| `new_claims` | `String` | 是 |
| `anchor_note` | `String` | 是 |
| `statement` | `String` | 是 |

使用该类型的端点：`/api/oa/:case_id/export/docx`

### `RedirectRequest`（请求体；定义于 `src/routes/idea.rs:38`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `restart_from` | `Option<String>` | 是 |
| `technical_domain` | `Option<String>` | 是 |
| `add_queries` | `Option<Vec<String>>` | 是 |
| `reason` | `Option<String>` | 是 |
| `research_state` | `Option<ResearchStateUpdateRequest>` | 是 |

使用该类型的端点：`/api/idea/:id/redirect`

### `RemoteSyncRequest`（请求体；定义于 `src/routes/patent_remote_sync.rs:55`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `mode` | `String` | 是 |
| `url` | `String` | 是 |
| `username` | `String` | 是 |
| `password` | `Option<String>` | 是 |
| `clear_password` | `bool` | 是 |
| `token` | `Option<String>` | 是 |
| `clear_token` | `bool` | 是 |
| `ipc_prefix` | `String` | 是 |
| `lightweight` | `bool` | 是 |
| `auto_interval_mins` | `Option<u64>` | 是 |
| `allow_private_lan` | `Option<bool>` | 是 |
| `action` | `String` | 是 |
| `force` | `bool` | 是 |

使用该类型的端点：`/api/patents/remote-sync`

### `ReplaceClaimsRequest`（请求体；定义于 `src/routes/idea_ops.rs:255`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `claims` | `Vec<UpsertClaimNodeRequest>` | 是 |

使用该类型的端点：`/api/ideas/:id/claims`

### `ResearchStateUpdateRequest`（请求体；定义于 `src/routes/idea.rs:30`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `current_hypothesis` | `Option<String>` | 是 |
| `excluded_paths` | `Option<Vec<String>>` | 是 |
| `open_questions` | `Option<Vec<String>>` | 是 |
| `verified_claims` | `Option<Vec<String>>` | 是 |

使用该类型的端点：`/api/idea/:id/research-state`

### `ResolveTitlesRequest`（请求体；定义于 `src/routes/patent.rs:720`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `patents` | `Vec<ResolveTitleItem>` | 否 |

使用该类型的端点：`/api/patent/resolve-chinese-titles`

### `SearchRequest`（请求体；定义于 `src/types/search.rs:23`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `query` | `String` | 否 |
| `page` | `usize` | 是 |
| `page_size` | `usize` | 是 |
| `country` | `Option<String>` | 是 |
| `date_from` | `Option<String>` | 是 |
| `date_to` | `Option<String>` | 是 |
| `search_type` | `Option<String>` | 是 |
| `sort_by` | `Option<String>` | 是 |
| `ipc` | `Option<String>` | 是 |
| `cpc` | `Option<String>` | 是 |
| `region` | `Option<String>` | 是 |
| `language` | `Option<Lang>` | 是 |
| `assignee` | `Option<String>` | 是 |
| `exact_assignee` | `bool` | 是 |

使用该类型的端点：`/api/search`、`/api/search/stats`、`/api/search/export`、`/api/search/export/xlsx`、`/api/search/online`

### `SearchResult`（响应；定义于 `src/types/search.rs:68`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `patents` | `Vec<PatentSummary>` | 否 |
| `total` | `usize` | 否 |
| `page` | `usize` | 否 |
| `page_size` | `usize` | 否 |
| `search_type` | `Option<String>` | 是 |
| `matched_fields` | `Option<Vec<String>>` | 是 |
| `applied_filter` | `Option<String>` | 是 |
| `reason` | `Option<String>` | 是 |
| `categories` | `Option<Vec<CategoryGroup>>` | 是 |
| `dedup_removed` | `usize` | 是 |

使用该类型的端点：`/api/search`

### `SyncFolderRequest`（请求体；定义于 `src/routes/patent_import.rs:66`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `folder_path` | `String` | 否 |
| `ipc_prefix` | `String` | 是 |
| `lightweight` | `bool` | 是 |
| `save_only` | `bool` | 是 |
| `force` | `bool` | 是 |
| `async_mode` | `bool` | 是 |
| `auto_interval_mins` | `Option<u64>` | 是 |

使用该类型的端点：`/api/patents/sync-folder`

### `UpdateLegalStatusRequest`（请求体；定义于 `src/routes/patent.rs:1927`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `legal_status` | `String` | 否 |

使用该类型的端点：`/api/patent/:id/legal-status`

### `UpsertClaimNodeRequest`（请求体；定义于 `src/routes/idea_ops.rs:233`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `id` | `Option<String>` | 是 |
| `claim_number` | `u32` | 否 |
| `claim_type` | `String` | 是 |
| `parent_claim_id` | `Option<String>` | 是 |
| `content` | `String` | 否 |

使用该类型的端点：`/api/idea/:id/claim-tree`

## 嵌套类型（只展开一层）

上面的类型字段里直接引用的结构体与枚举。再深一层不展开，避免把整棵类型树都倒进来。

### `CadArtifact`（struct；被 `CadDrawResponse` 引用；定义于 `src/patent.rs:61`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `id` | `String` | 否 |
| `context_kind` | `CadContextKind` | 否 |
| `context_id` | `String` | 否 |
| `parent_artifact_id` | `Option<String>` | 是 |
| `revision` | `i64` | 否 |
| `prompt` | `String` | 否 |
| `assumptions` | `Vec<String>` | 否 |
| `preview_rel_path` | `String` | 否 |
| `fcstd_rel_path` | `String` | 否 |
| `step_rel_path` | `Option<String>` | 是 |
| `validation` | `CadValidation` | 否 |
| `created_at` | `String` | 否 |

### `CategoryGroup`（struct；被 `SearchResult` 引用；定义于 `src/types/search.rs:94`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `label` | `String` | 否 |
| `count` | `usize` | 否 |

### `ClippedPatentInput`（struct；被 `ClipPatentsRequest` 引用；定义于 `src/routes/cnipa_companion.rs:72`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `patent_number` | `String` | 是 |
| `application_number` | `String` | 是 |
| `title` | `String` | 是 |
| `abstract_text` | `String` | 是 |
| `claims` | `String` | 是 |
| `description` | `String` | 是 |
| `applicant` | `String` | 是 |
| `inventor` | `String` | 是 |
| `filing_date` | `String` | 是 |
| `publication_date` | `String` | 是 |
| `grant_date` | `Option<String>` | 是 |
| `ipc_codes` | `Option<Value>` | 是 |
| `country` | `String` | 是 |
| `kind_code` | `String` | 是 |
| `legal_status` | `String` | 是 |
| `images` | `Option<Vec<String>>` | 是 |
| `source_url` | `String` | 是 |
| `pdf_url` | `String` | 是 |
| `source` | `String` | 是 |

### `CnipaUrls`（struct；被 `CnipaQueryResponse` 引用；定义于 `src/routes/cnipa_companion.rs:53`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `pss_advanced` | `String` | 否 |
| `pss_command` | `String` | 否 |
| `epub_search` | `String` | 否 |

### `Patent`（struct；被 `ImportRequest` 引用；定义于 `src/types/patent.rs:10`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `id` | `String` | 是 |
| `patent_number` | `String` | 否 |
| `title` | `String` | 否 |
| `abstract_text` | `String` | 是 |
| `description` | `String` | 是 |
| `claims` | `String` | 是 |
| `applicant` | `String` | 是 |
| `inventor` | `String` | 是 |
| `filing_date` | `String` | 是 |
| `publication_date` | `String` | 是 |
| `grant_date` | `Option<String>` | 是 |
| `ipc_codes` | `String` | 是 |
| `cpc_codes` | `String` | 是 |
| `priority_date` | `String` | 是 |
| `country` | `String` | 是 |
| `kind_code` | `String` | 是 |
| `family_id` | `Option<String>` | 是 |
| `legal_status` | `String` | 是 |
| `citations` | `String` | 是 |
| `cited_by` | `String` | 是 |
| `source` | `String` | 是 |
| `raw_json` | `String` | 是 |
| `created_at` | `String` | 是 |
| `images` | `String` | 是 |
| `pdf_url` | `String` | 是 |

### `PatentSummary`（struct；被 `SearchResult` 引用；定义于 `src/types/search.rs:104`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `id` | `String` | 否 |
| `patent_number` | `String` | 否 |
| `title` | `String` | 否 |
| `abstract_text` | `String` | 否 |
| `applicant` | `String` | 否 |
| `inventor` | `String` | 否 |
| `filing_date` | `String` | 否 |
| `country` | `String` | 否 |
| `relevance_score` | `Option<f64>` | 是 |
| `score_source` | `Option<String>` | 是 |
| `matched_fields` | `Option<Vec<String>>` | 是 |

### `ResolveTitleItem`（struct；被 `ResolveTitlesRequest` 引用；定义于 `src/routes/patent.rs:725`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `id` | `String` | 否 |
| `patent_number` | `Option<String>` | 是 |

### `TextAttachment`（struct；被 `IdeaChatRequest` 引用；定义于 `src/types/idea.rs:34`）

| 字段（JSON 名） | 类型 | 可省略 |
| --- | --- | --- |
| `name` | `String` | 否 |
| `content` | `String` | 否 |

### `CadContextKind`（enum；被 `CadDrawRequest`、`CadHistoryQuery` 引用；定义于 `src/patent.rs:35`）

取值：`idea`（Rust: `Idea`）、`patent`（Rust: `Patent`）、`oa`（Rust: `Oa`）

### `Lang`（enum；被 `SearchRequest` 引用；定义于 `src/search/model.rs:16`）

取值：`chinese`（Rust: `Chinese`）、`english`（Rust: `English`）、`all`（Rust: `All`）

## 字段抽取明细

每条路由只列**能从源码里直接看到**的东西：函数体内读取的键（`req["x"]` / `req.get("x")` / `get_*(&req, "x")`）
与 `json!({...})` 返回的**顶层键**。嵌套结构、经共享 helper 读取的键、运行时拼接的键不在此列——抽不到就写「未抽取到」。

### §4 GET `/api/cad/artifacts`

- 源码：`src/routes/cad.rs:165`
- 响应顶层键：`artifacts`

### §7 GET `/api/version`

- 源码：`src/routes/settings.rs:62`
- 响应顶层键：`build_time`、`db_path`、`git_branch`、`git_commit`、`templates`、`version`

### §8 GET `/api/oa/deadline-table`

- 源码：`src/oa_deadline.rs:170`
- 响应顶层键：`deadline_table`、`kind`、`valid_types`、`value`

### §9 GET `/api/oa/compute-deadline`

- 源码：`src/oa_deadline.rs:188`
- 响应顶层键：`error`

### §10 GET `/api/settings`

- 源码：`src/routes/settings.rs:83`
- 响应顶层键：`ai_api_key`、`ai_api_key_anthropic`、`ai_api_key_configured`、`ai_api_key_deepseek`、`ai_api_key_gemini`、`ai_api_key_openai`、`ai_api_key_openrouter`、`ai_api_key_qwen`、`ai_api_key_sensetime`、`ai_api_key_xiaomi`、`ai_api_key_zhipu`、`ai_base_url`、`ai_model`、`ai_model_expert`、`aioncad_workspace`、`bocha_configured`、`bocha_key`、`epo_configured`、`epo_key`、`epo_key_configured`、`epo_secret`、`epo_secret_configured`、`freecad_auto_start`、`freecad_platform_supported`、`gemini_cli_available`、`gemini_cli_enabled`、`gemini_cli_path`、`google_auth_mode`、`google_client_id`、`google_client_id_set`、`google_client_secret_set`、`google_oauth_connected`、`is_ollama`、`search_llm_daily_budget`、`search_rerank_enabled`、`serpapi_key_configured`、`serpapi_keys`、`umi_ocr_base_url`

### §11 POST `/api/settings/cad`

- 源码：`src/routes/settings.rs:209`
- 请求体：`CadSettingsRequest`（字段见上文类型表）
- 响应顶层键：`code`、`status`
- `status` 取值：error / ok

### §12 POST `/api/settings/search-agent`

- 源码：`src/routes/settings.rs:180`
- 读取的请求键：`daily_budget`、`rerank_enabled`
- 响应顶层键：`code`、`daily_budget`、`rerank_enabled`、`status`
- `status` 取值：error / ok

### §13 POST `/api/settings/serpapi`

- 源码：`src/routes/settings.rs:663`
- 读取的请求键：`api_keys`、`bocha_key`、`epo_key`、`epo_secret`
- 响应顶层键：`message`、`status`
- `status` 取值：error / ok

### §14 POST `/api/settings/ai`

- 源码：`src/routes/settings.rs:747`
- 读取的请求键：`ai_model_expert`、`api_key`、`base_url`、`gemini_cli_enabled`、`google_client_id`、`google_client_secret`、`model`
- 响应顶层键：`message`、`status`
- `status` 取值：error / ok

### §15 GET / POST `/api/settings/ai-budget`

- **GET** `routes::api_get_ai_budget`（`src/routes/settings.rs:1032`）
  - 响应顶层键：`message`、`status`
  - `status` 取值：error
- **POST** `routes::api_save_ai_budget`（`src/routes/settings.rs:1040`）
  - 读取的请求键：`daily_max_calls`、`daily_max_tokens`、`idea_max_tokens`
  - 响应顶层键：`message`、`status`
  - `status` 取值：error / ok

### §16 GET `/api/settings/model-router`

- 源码：`src/routes/settings.rs:997`
- 响应顶层键：`roles`、`status`
- `status` 取值：ok

### §17 GET `/api/settings/serpapi/balance`

- 源码：`src/routes/settings.rs:1082`
- 响应顶层键：`key_count`、`message`、`plan_name`、`remaining`、`searches_per_month`、`status`、`this_month_usage`、`total_usage`
- `status` 取值：error / ok

### §18 POST `/api/settings/epo/test`

- 源码：`src/routes/settings.rs:512`
- 读取的请求键：`epo_key`、`epo_secret`
- 响应顶层键：`expires_in`、`http_status`、`latency_ms`、`message`、`search_ok`、`status`、`token_ok`
- `status` 取值：error / ok

### §19 GET `/api/chat/:session_key`

- 源码：`src/routes/chat.rs:21`
- 响应顶层键：`limit`、`message`、`messages`、`offset`、`status`、`total`
- `status` 取值：error / ok

### §20 POST `/api/chat/:session_key/save`

- 源码：`src/routes/chat.rs:53`
- 读取的请求键：`content`、`role`
- 响应顶层键：`message`、`message_id`、`status`
- `status` 取值：error / ok

### §21 POST `/api/chat/:session_key/delete`

- 源码：`src/routes/chat.rs:90`
- 响应顶层键：`deleted`、`message`、`status`
- `status` 取值：error / ok

### §23 POST `/api/search/stats`

- 源码：`src/routes/search.rs:3326`
- 请求体：`SearchRequest`（字段见上文类型表）
- 响应顶层键：`applicants`、`countries`、`total`、`years`

### §26 POST `/api/search/online`

- 源码：`src/routes/search.rs:736`
- 请求体：`SearchRequest`（字段见上文类型表）
- 响应顶层键：`attempts`、`craap_scores`、`ipc_anchors`、`ipc_filtered_count`、`message`、`page`、`page_size`、`patent_number`、`patents`、`published_date`、`snippet`、`source`、`title`、`total`、`url`、`web_results`

### §27 POST `/api/search/source`

- 源码：`src/routes/search.rs:2142`
- 读取的请求键：`country`、`ipc`、`language`、`page`、`page_size`、`query`、`region`、`source`
- 响应顶层键：`attempts`、`craap_scores`、`error`、`ipc_anchors`、`ipc_filtered_count`、`page`、`page_size`、`patents`、`source`、`total`

### §28 POST `/api/search/omni`

- 源码：`src/routes/search.rs:2658`
- 读取的请求键：`assignee`、`country`、`date_from`、`date_to`、`exact_assignee`、`ipc`、`language`、`page`、`page_size`、`query`、`region`、`scope`
- 响应顶层键：`ai_expanded_terms`、`ai_expanded_zh_terms`、`attempts`、`craap_scores`、`error`、`expansion_strategy`、`ipc_anchors`、`page`、`page_size`、`patents`、`scope`、`source`、`source_breakdown`、`total`、`uncovered_cjk_terms`

### §29 POST `/api/search/vector`

- 源码：`src/routes/search.rs:1659`
- 读取的请求键：`country`、`date_from`、`date_to`、`ipc`、`limit`、`page`、`page_size`、`query`、`rrf_k`、`sort_by`
- 响应顶层键：`abstract_text`、`applicant`、`bm25_count`、`bulk_write_active`、`country`、`craap_scores`、`dedup_removed`、`degraded`、`error`、`filing_date`、`fused_score`、`id`、`index_status`、`inventor`、`ipc_anchors`、`ipc_codes`、`ipc_filtered_count`、`matched_section_tag`、`matched_snippet`、`message`、`method`、`page`、`page_size`、`patent_number`、`patents`、`publication_date`、`relevance_score`、`rrf_k`、`score_source`、`source`、`status`、`title`、`total`、`vector_count`、`vector_score`
- `status` 取值：busy / degraded

### §30 POST `/api/search/expand-citations`

- 源码：`src/routes/search.rs:4051`
- 读取的请求键：`limit`、`query`、`seed_ids`、`seed_numbers`
- 响应顶层键：`breakdown`、`elapsed_ms`、`error`、`patents`、`seed_count`、`top_ipcs`、`total`

### §31 POST `/api/search/analyze`

- 源码：`src/routes/ai.rs:939`
- 读取的请求键：`patents`、`query`
- 响应顶层键：`analysis`、`error`、`status`
- `status` 取值：ok

### §32 POST `/api/patent/fetch`

- 源码：`src/routes/patent.rs:18`
- 请求体：`FetchPatentRequest`（字段见上文类型表）
- 响应顶层键：`message`、`patent`、`status`
- `status` 取值：error / ok

### §33 GET `/api/patent/enrich/:id`

- 源码：`src/routes/patent.rs:42`
- 响应顶层键：`message`、`patent`、`status`
- `status` 取值：error / ok

### §34 GET `/api/patent/enrich-free/:id`

- 源码：`src/routes/patent.rs:322`
- 响应顶层键：`message`、`patent`、`remaining_secs`、`status`
- `status` 取值：cooldown / error / ok

### §35 POST `/api/patent/:id/extract-pdf-drawings`

- 源码：`src/routes/patent.rs:367`
- 响应顶层键：`count`、`images`、`message`、`pdf_url`、`status`
- `status` 取值：error / ok

### §36 GET `/api/patents/backfill-status`

- 源码：`src/routes/patent.rs:446`
- 响应顶层键：`message`、`status`
- `status` 取值：error

### §37 POST `/api/patents/backfill-index`

- 源码：`src/routes/patent.rs:466`
- 响应顶层键：`bulk_write_active`、`done`、`message`、`processed`、`status`
- `status` 取值：busy / error

### §39 POST `/api/patent/pdf/extract-text`

- 源码：`src/routes/upload.rs:3282`
- 响应顶层键：`char_count`、`error`、`full_text`、`method`、`page`、`page_count`、`pages`、`status`、`text`、`total_chars`
- `status` 取值：ok

### §40 GET `/api/patent/image-proxy`

- 源码：`src/routes/patent.rs:1684`
- 读取的查询键：`url`
- 响应顶层键：未抽取到（动态构造或非 JSON 响应）

### §41 GET `/api/patent/lookup/:number`

- 源码：`src/routes/patent.rs:635`
- 读取的查询键：`fetch`
- 响应顶层键：`message`、`patent`、`status`
- `status` 取值：error / ok

### §42 POST `/api/patent/lookup-or-fetch`

- 源码：`src/routes/patent.rs:832`
- 读取的请求键：`patent_number`
- 响应顶层键：`message`、`patent`、`source`、`status`
- `status` 取值：error / ok

### §43 POST `/api/patent/resolve-chinese-titles`

- 源码：`src/routes/patent.rs:731`
- 请求体：`ResolveTitlesRequest`（字段见上文类型表）
- 响应顶层键：`status`、`titles`
- `status` 取值：ok

### §44 GET `/api/patent/similar/:id`

- 源码：`src/routes/patent.rs:1111`
- 响应顶层键：`error`、`similar`、`source`

### §45 GET / POST / PATCH `/api/patent/:id/legal-status`

- **GET** `routes::api_patent_legal_status`（`src/routes/patent.rs:1835`）
  - 响应顶层键：`message`、`result`、`status`
  - `status` 取值：error / ok
- **POST** `routes::api_update_patent_legal_status`（`src/routes/patent.rs:1932`）
  - 请求体：`UpdateLegalStatusRequest`（字段见上文类型表）
  - 响应顶层键：`badge_color`、`legal_status`、`message`、`normalized_status`、`patent_id`、`status`
  - `status` 取值：error / ok
- **PATCH** `routes::api_update_patent_legal_status`（`src/routes/patent.rs:1932`）
  - 请求体：`UpdateLegalStatusRequest`（字段见上文类型表）
  - 响应顶层键：`badge_color`、`legal_status`、`message`、`normalized_status`、`patent_id`、`status`
  - `status` 取值：error / ok

### §46 GET `/api/patent/:id/citation-graph`

- 源码：`src/routes/patent.rs:1984`
- 响应顶层键：`badge_color`、`cited_patents`、`citing_patents`、`country`、`edges`、`family_id`、`family_patents`、`from`、`id`、`label`、`legal_status`、`message`、`nodes`、`normalized_status`、`patent_number`、`relation`、`role`、`status`、`title`、`to`
- `status` 取值：error / ok

### §47 POST `/api/ai/chat`

- 源码：`src/routes/ai.rs:490`
- 请求体：`AiChatRequest`（字段见上文类型表）
- 响应顶层键：`content`、`image_url`、`messages`、`model`、`role`、`temperature`、`text`、`type`

### §49 POST `/api/ai/chat/conclusions`

- 源码：`src/routes/ai.rs:676`
- 读取的请求键：`history`、`patent_id`、`session_key`
- 响应顶层键：`conclusions`、`error`、`status`
- `status` 取值：ok

### §50 GET `/api/auth/google/url`

- 源码：`src/routes/auth.rs:433`
- 响应顶层键：`error`、`redirect_uri`、`url`

### §52 POST `/api/auth/google/exchange`

- 源码：`src/routes/auth.rs:499`
- 响应顶层键：`error`、`expires_in`、`has_refresh_token`、`message`、`status`
- `status` 取值：ok

### §53 GET `/api/auth/google/status`

- 源码：`src/routes/auth.rs:608`
- 响应顶层键：`auth_mode`、`client_id_set`、`client_secret_set`、`has_credentials`、`has_token`、`refresh_token_set`、`token_expired`、`token_expiry`

### §54 GET `/api/auth/gcloud/status`

- 源码：`src/routes/auth.rs:95`
- 响应顶层键：`adc_email`、`adc_file_exists`、`adc_file_path`、`adc_type`、`gcloud_available`、`has_token`、`is_gcloud_mode`、`token_expired`

### §55 POST `/api/auth/gcloud/login`

- 源码：`src/routes/auth.rs:151`
- 响应顶层键：`expires_in`、`message`、`method`、`status`
- `status` 取值：error / ok

### §57 POST `/api/ai/compare`

- 源码：`src/routes/ai.rs:857`
- 读取的请求键：`items`、`patent_id1`、`patent_id2`
- 响应顶层键：未抽取到（动态构造或非 JSON 响应）

### §58 POST `/api/ai/claims`

- 源码：`src/routes/ai.rs:1076`
- 读取的请求键：`patent_id`
- 响应顶层键：`analysis`、`error`、`status`
- `status` 取值：ok

### §59 POST `/api/ai/risk`

- 源码：`src/routes/ai.rs:1112`
- 读取的请求键：`patent_ids`、`product_description`
- 响应顶层键：`analysis`、`error`、`status`
- `status` 取值：ok

### §60 POST `/api/ai/compare-matrix`

- 源码：`src/routes/ai.rs:1197`
- 读取的请求键：`items`、`patent_ids`
- 响应顶层键：`analysis`、`error`、`status`
- `status` 取值：ok

### §61 POST `/api/ai/batch-summarize`

- 源码：`src/routes/ai.rs:1311`
- 读取的请求键：`patent_ids`
- 响应顶层键：`error`、`id`、`patent_number`、`status`、`summaries`、`summary`、`title`
- `status` 取值：ok

### §62 POST `/api/ai/inventiveness-analysis`

- 源码：`src/routes/ai.rs:1490`
- 读取的请求键：`reference_ids`、`references`
- 响应顶层键：`analysis`、`error`、`status`
- `status` 取值：ok

### §63 POST `/api/ai/office-action-response`

- 源码：`src/routes/oa_core.rs:73`
- 读取的请求键：`depth`、`discuss`、`first_exam_context`、`force`、`historical_constraints`、`my_patent`、`my_patent_id`、`oa_date`、`oa_type`、`office_action`、`references`、`strategy_hint`
- 响应顶层键：`analysis`、`cached`、`error`、`patent_number`、`patent_title`、`status`、`version`
- `status` 取值：ok

### §64 POST `/api/ai/office-action-response/stream`

- 源码：`src/routes/oa_core.rs:342`
- 读取的请求键：`case_meta`、`depth`、`discuss`、`first_exam_context`、`historical_constraints`、`my_patent`、`my_patent_id`、`oa_date`、`oa_type`、`office_action`、`references`、`strategy_hint`
- 响应顶层键：未抽取到（动态构造或非 JSON 响应）

### §65 POST `/api/ai/oa-generate-response-letter`

- 源码：`src/routes/oa_core.rs:665`
- 读取的请求键：`analysis`、`analysis_source`、`case_meta`、`current_claims`、`discussion`、`discussion_id`、`historical_constraints`、`oa_date`、`oa_full_text`、`oa_type`、`office_action`、`references`
- 响应顶层键：未抽取到（动态构造或非 JSON 响应）

### §66 POST `/api/ai/oa-discuss`

- 源码：`src/routes/oa_core.rs:1103`
- 读取的请求键：`analysis`、`applicant_name`、`discussion`、`discussion_id`、`file_base64`、`file_name`、`file_text`、`file_type`、`message`、`oa_text`、`oa_type`、`office_action`、`patent_number`
- 响应顶层键：`content`、`role`

### §67 POST `/api/ai/oa-fetch-refs`

- 源码：`src/routes/oa_assist.rs:6`
- 读取的请求键：`oa_text`
- 响应顶层键：`abstract`、`claims`、`context`、`description`、`found`、`found_count`、`full_text`、`message`、`pub_number`、`refs`、`source`、`status`、`title`、`total`
- `status` 取值：error / ok

### §68 POST `/api/ai/oa-panel`

- 源码：`src/routes/oa_assist.rs:127`
- 读取的请求键：`my_patent`、`oa_text`、`refs`
- 响应顶层键：`chair`、`error`、`rebuttals`、`roles`、`status`、`synthesis`
- `status` 取值：ok

### §69 POST `/api/ai/oa-history-compare`

- 源码：`src/routes/oa_assist.rs:308`
- 读取的请求键：`current_oa_text`、`current_oa_type`、`patent_id`
- 响应顶层键：`analysis`、`error`、`history_count`、`message`、`status`
- `status` 取值：no_history / ok

### §70 POST `/api/ai/oa-examiner-preview`

- 源码：`src/routes/oa_assist.rs:376`
- 读取的请求键：`my_patent`、`oa_text`、`response_text`
- 响应顶层键：`error`、`preview`、`status`
- `status` 取值：ok

### §71 POST `/api/ai/oa-defense-analysis`

- 源码：`src/routes/oa_assist.rs:423`
- 读取的请求键：`claims`、`my_patent`
- 响应顶层键：`analysis`、`error`、`status`
- `status` 取值：ok

### §72 POST `/api/ai/oa-strategy-recommend`

- 源码：`src/routes/oa_assist.rs:478`
- 读取的请求键：`my_patent`、`oa_text`、`oa_type`、`refs`
- 响应顶层键：`error`、`status`、`strategies`
- `status` 取值：ok

### §73 POST `/api/ai/oa-quality-score`

- 源码：`src/routes/oa_assist.rs:516`
- 读取的请求键：`my_patent`、`oa_text`、`response_text`
- 响应顶层键：`error`
- `status` 取值：ok

### §74 POST `/api/ai/audit-checks`

- 源码：`src/routes/audit.rs:17`
- 读取的请求键：`ai_output`、`case_id`、`documents`、`golden_output`、`key_terms`、`known_features`、`oa_text`、`patent_id`、`pdf_text`、`response_draft`、`response_text`、`submitted_claim_count`、`submitted_claims`
- 响应顶层键：`actual_sources`、`case_id`、`char_diff_count`、`citations`、`claimed_source`、`concluding_paragraph`、`count`、`covered_features`、`dependent_claim_evaluations`、`distinction_features`、`doc_id`、`entries`、`entry_count`、`error`、`estoppel_check`、`evaluated_claims`、`feature`、`feature_coverage`、`features`、`filing_date`、`filing_info`、`filing_serial`、`found_in_original`、`involved_claims`、`ipc`、`is_correct`、`is_reliable`、`match_position`、`method`、`misattribution_count`、`mismatch_count`、`note`、`paraphrase_text`、`passed`、`publication_number`、`quoted_text`、`redline_count`、`rejected_claims`、`relevance_type`、`response_deadline_months`、`response_deadline_text`、`results`、`risk_warning`、`rule_description`、`rule_id`、`segment_count`、`segments`、`severity`、`similarity`、`skipped`、`status`、`summary`、`term_coverage_diff`、`text_length`、`total_rounds`、`uncovered_features`、`unevaluated_claims`、`violating_text`、`violations`
- `status` 取值：available / ok

### §75 POST `/api/ai/prohibition-check`

- 源码：`src/routes/audit.rs:289`
- 读取的请求键：`response_text`
- 响应顶层键：`count`、`error`、`rule_description`、`rule_id`、`severity`、`status`、`summary`、`violating_text`、`violations`
- `status` 取值：ok

### §76 POST `/api/ai/oa-claim-simulate`

- 源码：`src/routes/oa_assist.rs:677`
- 读取的请求键：`modified_claims`、`oa_text`、`original_claims`、`refs`
- 响应顶层键：`error`、`raw`、`simulation`、`status`
- `status` 取值：ok

### §77 POST `/api/ai/oa-collect-evidence`

- 源码：`src/routes/oa_assist.rs:850`
- 读取的请求键：`my_patent`、`oa_text`、`refs`
- 响应顶层键：`evidence`、`message`、`stats`、`status`、`summary`
- `status` 取值：error / ok

### §78 POST `/api/ai/oa-adversarial`

- 源码：`src/routes/oa_assist.rs:922`
- 读取的请求键：`claims`、`focus`、`goal_threshold`、`my_patent`、`oa_text`、`refs`、`rounds`
- 响应顶层键：`confidence_score`、`converged`、`error`、`final_response`、`goal_achieved`、`goal_threshold`、`rounds_completed`、`status`、`transcript`、`weak_points`
- `status` 取值：ok

### §79 POST `/api/ai/vision-figure-check`

- 源码：`src/routes/oa_assist.rs:1023`
- 读取的请求键：`image_base64_urls`、`patent_id`、`spec_text`
- 响应顶层键：未抽取到（动态构造或非 JSON 响应）

### §80 POST `/api/ai/oa-feature-matrix`

- 源码：`src/routes/oa_assist.rs:1101`
- 读取的请求键：`claims`、`refs`、`spec_text`
- 响应顶层键：未抽取到（动态构造或非 JSON 响应）

### §81 GET `/api/oa/history/all`

- 源码：`src/routes/oa_core.rs:1469`
- 响应顶层键：`analyses`、`message`、`status`
- `status` 取值：error / ok

### §82 GET `/api/oa/history/:patent_number`

- 源码：`src/routes/oa_core.rs:1458`
- 响应顶层键：`analyses`、`message`、`status`
- `status` 取值：error / ok

### §83 GET `/api/oa/history/detail/:id`

- 源码：`src/routes/oa_core.rs:1480`
- 响应顶层键：`analysis`、`message`、`status`
- `status` 取值：error / ok

### §84 POST `/api/oa/history/:id/delete`

- 源码：`src/routes/oa_core.rs:1632`
- 响应顶层键：`message`、`status`
- `status` 取值：error / ok

### §85 GET `/api/oa/history/:patent_number/diff`

- 源码：`src/routes/oa_diff.rs:21`
- 响应顶层键：`added_refs`、`analyses`、`analysis_diff`、`analysis_full`、`analysis_preview`、`created_at`、`depth`、`depth_changed`、`diffs`、`first_exam_context`、`from_analysis_preview`、`from_claim_changes`、`from_date`、`from_depth`、`from_oa_type`、`from_version`、`history`、`message`、`new_reasons`、`oa_type`、`oa_type_changed`、`overcome_reasons`、`patent_number`、`patent_title`、`ref_diff`、`removed_refs`、`status`、`to_analysis_preview`、`to_claim_changes`、`to_date`、`to_depth`、`to_oa_type`、`to_version`、`total_rounds`、`version`
- `status` 取值：error / ok

### §86 GET `/api/oa/discussions/:patent_number`

- 源码：`src/routes/oa_core.rs:1536`
- 响应顶层键：`discussions`、`message`、`status`
- `status` 取值：error / ok

### §87 GET `/api/oa/discussions/:patent_number/:discussion_id`

- 源码：`src/routes/oa_core.rs:1547`
- 响应顶层键：`discussion`、`message`、`status`
- `status` 取值：error / ok

### §88 POST `/api/oa/discussions/import`

- 源码：`src/routes/oa_core.rs:1569`
- 读取的请求键：`messages`、`oa_text`、`patent_number`
- 响应顶层键：`content`、`discussion_id`、`message`、`ok`、`role`、`status`
- `status` 取值：error / ok

### §89 POST `/api/oa/export-docx`

- 源码：`src/routes/oa_core.rs:1749`
- 读取的请求键：`applicant`、`oa_type`、`patent_number`、`response_text`
- 响应顶层键：`docx`、`error`、`status`
- `status` 取值：ok

### §90 POST `/api/export/docx`

- 源码：`src/routes/oa_export.rs:789`
- 读取的请求键：`content`、`filename`、`markdown`、`subtitle`、`title`
- 响应顶层键：`error`

### §92 POST `/api/oa/export`

- 源码：`src/routes/oa_export.rs:314`
- 读取的请求键：未抽取到（可能经共享 helper 读取）
- 响应顶层键：`error`、`status`
- `status` 取值：error

### §94 GET `/api/oa/rounds/:patent_id`

- 源码：`src/routes/oa_rounds.rs:15`
- 响应顶层键：`count`、`message`、`patent_id`、`rounds`、`status`
- `status` 取值：error / ok

### §95 GET `/api/oa/:case_id/rounds/diff`

- 源码：`src/routes/oa_rounds.rs:308`
- 响应顶层键：`accepted_features`、`case_id`、`consistency_redlines`、`message`、`new_rejection_grounds`、`newly_introduced_prior_art`、`prompt_constraints_block`、`status`、`summary`、`timeline`、`total_rounds`、`transitions`
- `status` 取值：error / ok

### §96 POST `/api/oa/rounds`

- 源码：`src/routes/oa_rounds.rs:41`
- 读取的请求键：`notes`、`oa_date`、`oa_text`、`patent_id`、`quality_score`、`response_date`、`response_text`、`result`、`result_date`、`round_type`、`strategy_used`
- 响应顶层键：`message`、`round`、`status`
- `status` 取值：error / ok

### §97 PUT `/api/oa/rounds/update/:id`

- 源码：`src/routes/oa_rounds.rs:156`
- 读取的请求键：`notes`、`oa_date`、`oa_text`、`quality_score`、`response_date`、`response_text`、`result`、`result_date`、`strategy_used`
- 响应顶层键：`message`、`round`、`status`
- `status` 取值：error / ok

### §98 GET `/api/oa/timeline/:patent_id`

- 源码：`src/routes/oa_rounds.rs:231`
- 响应顶层键：`analyses`、`has_response`、`has_result`、`patent_id`、`round`、`status`、`summary`、`timeline`
- `status` 取值：ok

### §99 POST `/api/ai/check-amendments`

- 源码：`src/routes/oa_core.rs:1643`
- 读取的请求键：`amended_claims`、`office_action`、`original_claims`
- 响应顶层键：`analysis`、`error`、`status`
- `status` 取值：ok

### §100 POST `/api/ai/threat-assessment`

- 源码：`src/routes/oa_core.rs:1680`
- 读取的请求键：`my_claims`、`patents`
- 响应顶层键：`analysis`、`error`、`status`
- `status` 取值：ok

### §101 POST `/api/ai/claim-chart`

- 源码：`src/routes/oa_core.rs:1711`
- 读取的请求键：`my_claims`、`prior_art`
- 响应顶层键：`analysis`、`error`、`status`
- `status` 取值：ok

### §102 GET `/api/ai/cost`

- 源码：`src/routes/oa_core.rs:1786`
- 响应顶层键：`error`

### §103 GET `/api/ai/cost/records`

- 源码：`src/routes/oa_core.rs:1797`
- 响应顶层键：`count`、`error`、`records`、`status`
- `status` 取值：ok

### §104 POST `/api/ai/cost/record`

- 源码：`src/routes/oa_core.rs:1812`
- 读取的请求键：`duration_ms`、`estimated_cost_cents`、`input_tokens`、`model`、`output_tokens`、`pipeline_run_id`、`provider`、`step`
- 响应顶层键：`error`、`id`、`status`
- `status` 取值：ok

### §105 POST `/api/idea/submit`

- 源码：`src/routes/idea.rs:176`
- 请求体：`IdeaSubmitRequest`（字段见上文类型表）
- 响应顶层键：`id`、`message`、`status`
- `status` 取值：error / ok

### §106 POST `/api/idea/decompose`

- 源码：`src/routes/idea_reports.rs:1088`
- 读取的请求键：`description`、`title`、`use_ai`
- 响应顶层键：`message`、`quadruple`、`status`
- `status` 取值：error / ok

### §107 POST `/api/idea/analyze`

- 源码：`src/routes/idea.rs:230`
- 读取的请求键：`id`
- 响应顶层键：`idea`、`message`、`status`
- `status` 取值：error / ok

### §108 POST `/api/idea/pipeline`

- 源码：`src/routes/idea.rs:1213`
- 读取的请求键：`id`
- 响应顶层键：`message`、`status`
- `status` 取值：error / ok

### §109 POST `/api/ideas/batch-compare`

- 源码：`src/routes/idea_reports.rs:654`
- 读取的请求键：`idea_ids`
- 响应顶层键：`description`、`id`、`ideas`、`message`、`novelty_score`、`similarity_matrix`、`status`、`title`
- `status` 取值：error / ok

### §110 GET `/api/idea/list`

- 源码：`src/routes/idea.rs:432`
- 响应顶层键：`ideas`、`message`、`status`
- `status` 取值：error / ok

### §111 GET `/api/idea/:id`

- 源码：`src/routes/idea.rs:389`
- 响应顶层键：`idea`、`message`、`status`
- `status` 取值：error / ok

### §112 POST `/api/idea/:id/delete`

- 源码：`src/routes/idea.rs:447`
- 响应顶层键：`message`、`status`
- `status` 取值：error / ok

### §114 POST `/api/idea/:id/resume`

- 源码：`src/routes/idea.rs:1412`
- 响应顶层键：`id`、`message`、`status`
- `status` 取值：error / ok

### §115 GET / POST `/api/idea/:id/research-state`

- **GET** `routes::api_idea_research_state`（`src/routes/idea_ops.rs:11`）
  - 响应顶层键：`message`、`research_state`、`source`、`status`
  - `status` 取值：error / ok
- **POST** `routes::api_idea_research_state_update`（`src/routes/idea_ops.rs:30`）
  - 请求体：`ResearchStateUpdateRequest`（字段见上文类型表）
  - 响应顶层键：`message`、`research_state`、`status`
  - `status` 取值：error / ok

### §116 POST `/api/idea/:id/redirect`

- 源码：`src/routes/idea_ops.rs:51`
- 请求体：`RedirectRequest`（字段见上文类型表）
- 响应顶层键：`message`、`reason`、`restart_from`、`status`
- `status` 取值：error / ok

### §117 GET `/api/idea/:id/report`

- 源码：`src/routes/idea_reports.rs:8`
- 读取的查询键：`type`、`version_id`
- 响应顶层键：`message`、`patent_results`、`report`、`report_type`、`status`、`web_results`
- `status` 取值：error / ok

### §119 GET `/api/ai/models`

- 源码：`src/routes/idea_ops.rs:906`
- 读取的查询键：`provider`
- 响应顶层键：`base_url`、`configured`、`count`、`error`、`id`、`models`、`name`、`provider`、`providers`、`status`、`total_count`
- `status` 取值：error / not_configured / not_found / ok / timeout

### §120 POST `/api/idea/:id/chat`

- 源码：`src/routes/idea.rs:612`
- 请求体：`IdeaChatRequest`（字段见上文类型表）
- 响应顶层键：`content`、`error`、`image_url`、`message`、`messages`、`model`、`role`、`status`、`temperature`、`text`、`type`
- `status` 取值：ok

### §121 GET `/api/idea/:id/evidence`

- 源码：`src/routes/idea.rs:482`
- 响应顶层键：`count`、`evidence`、`message`、`status`
- `status` 取值：error / ok

### §122 GET `/api/idea/:id/kernel-report`

- 源码：`src/routes/idea.rs:501`
- 响应顶层键：`current_step`、`kernel_report`、`message`、`snapshot_source`、`status`
- `status` 取值：error / no_kernel_report / no_snapshot / ok

### §123 GET `/api/idea/:id/messages`

- 源码：`src/routes/idea.rs:1104`
- 响应顶层键：`content`、`created_at`、`error`、`id`、`messages`、`role`

### §124 GET `/api/idea/:id/token-usage`

- 源码：`src/routes/idea.rs:1091`
- 响应顶层键：`message`、`status`
- `status` 取值：error

### §125 GET `/api/idea/:id/chat/conclusions`

- 源码：`src/routes/idea_reports.rs:529`
- 响应顶层键：`conclusions`、`error`、`status`
- `status` 取值：ok

### §126 GET `/api/idea/:id/chat/conversation`

- 源码：`src/routes/idea_reports.rs:508`
- 响应顶层键：`content`、`created_at`、`error`、`idea`、`messages`、`role`、`status`
- `status` 取值：ok

### §127 POST `/api/idea/:id/summarize`

- 源码：`src/routes/idea_reports.rs:597`
- 响应顶层键：`error`、`status`、`summary`
- `status` 取值：ok

### §128 GET / POST `/api/ideas/:id/feature-cards`

- **GET** `routes::api_get_feature_cards`（`src/routes/feature_cards.rs:16`）
  - 响应顶层键：`cards`、`message`、`status`
  - `status` 取值：error / ok
- **POST** `routes::api_create_feature_card`（`src/routes/feature_cards.rs:50`）
  - 请求体：`CreateFeatureCardRequest`（字段见上文类型表）
  - 响应顶层键：`card`、`message`、`status`
  - `status` 取值：error / ok

### §129 POST `/api/ideas/:id/feature-cards/generate`

- 源码：`src/routes/feature_cards.rs:727`
- 响应顶层键：`cad_prompts`、`cards`、`message`、`source`、`status`
- `status` 取值：error / ok

### §131 POST `/api/ideas/:id/control-prototype`

- 源码：`src/routes/idea_reports.rs:1690`
- 响应顶层键：`message`、`status`
- `status` 取值：error

### §132 POST `/api/ideas/:id/fto-scan`

- 源码：`src/routes/idea_reports.rs:1730`
- 响应顶层键：`message`、`status`
- `status` 取值：error

### §133 POST `/api/ideas/:id/fto/adopt-design-around`

- 源码：`src/routes/idea_reports.rs:1810`
- 读取的请求键：`approach`、`patent_number`、`title`
- 响应顶层键：`adopted`、`error`、`excluded_paths`、`status`
- `status` 取值：error / ok

### §134 GET / POST `/api/ideas/:id/experiments`

- **GET** `routes::api_idea_experiments_list`（`src/routes/experiments.rs:170`）
  - 响应顶层键：`count`、`error`、`experiments`、`status`
  - `status` 取值：error / ok
- **POST** `routes::api_idea_experiments_create`（`src/routes/experiments.rs:59`）
  - 读取的请求键：`csv`、`format`、`notes`、`raw_data`、`title`、`x_column`
  - 响应顶层键：`error`、`experiment`、`status`、`svg`
  - `status` 取值：error / ok

### §135 DELETE `/api/ideas/:id/experiments/:exp_id`

- 源码：`src/routes/experiments.rs:200`
- 响应顶层键：`error`、`status`
- `status` 取值：error / ok

### §136 GET `/api/ideas/:id/experiments/:exp_id/svg`

- 源码：`src/routes/experiments.rs:228`
- 响应顶层键：`error`、`status`
- `status` 取值：error

### §140 GET `/api/feature-cards/diff`

- 源码：`src/routes/feature_cards.rs:132`
- 响应顶层键：`card_a`、`card_b`、`diff`、`diff_type`、`fallback_used`、`message`、`minimal_diff_v2`、`novelty_reason`、`novelty_significance`、`semantically_equivalent`、`status`
- `status` 取值：error / ok

### §141 PUT `/api/ideas/:id/claims`

- 源码：`src/routes/idea_ops.rs:261`
- 请求体：`ReplaceClaimsRequest`（字段见上文类型表）
- 响应顶层键：`claim_number`、`claim_type`、`claims`、`content`、`count`、`created_at`、`id`、`idea_id`、`message`、`parent_claim_id`、`status`
- `status` 取值：error / ok

### §142 POST `/api/ideas/:id/claims/validate`

- 源码：`src/routes/idea_ops.rs:617`
- 响应顶层键：`message`、`status`
- `status` 取值：error

### §143 GET / POST `/api/idea/:id/claim-tree`

- **GET** `routes::api_idea_claim_tree`（`src/routes/idea_ops.rs:164`）
  - 响应顶层键：`claim_number`、`claim_type`、`claims`、`content`、`created_at`、`description`、`id`、`message`、`novelty_flag`、`parent_claim_id`、`status`
  - `status` 取值：error / ok
- **POST** `routes::api_idea_claim_node_upsert`（`src/routes/idea_ops.rs:457`）
  - 请求体：`UpsertClaimNodeRequest`（字段见上文类型表）
  - 响应顶层键：`claim`、`message`、`status`
  - `status` 取值：error / ok

### §144 DELETE `/api/idea/:id/claim-tree/:claim_id`

- 源码：`src/routes/idea_ops.rs:572`
- 响应顶层键：`message`、`status`
- `status` 取值：error / ok

### §145 POST `/api/idea/:id/iterate`

- 源码：`src/routes/idea_reports.rs:754`
- 响应顶层键：`iteration`、`message`、`status`
- `status` 取值：error / ok

### §146 GET `/api/idea/:id/checkpoints`

- 源码：`src/routes/idea_reports.rs:872`
- 响应顶层键：`auto_refill_rounds`、`branch_id`、`checkpoints`、`created_at`、`excluded_paths_count`、`research_state`、`status`、`step`、`step_label`、`version_id`、`version_number`
- `status` 取值：ok

### §147 POST `/api/idea/:id/checkpoint/rollback`

- 源码：`src/routes/idea_reports.rs:920`
- 读取的请求键：`add_excluded_path`、`branch_name`、`override_description`、`override_keywords`、`target_step`、`version_id`
- 响应顶层键：`branch_id`、`branch_name`、`excluded_paths_count`、`message`、`status`、`target_step`
- `status` 取值：error / ok

### §148 GET `/api/idea/:id/versions`

- 源码：`src/routes/idea_ops.rs:722`
- 响应顶层键：`branch_id`、`created_at`、`current_step`、`id`、`message`、`status`、`version_number`、`versions`
- `status` 取值：error / ok

### §149 GET `/api/idea/:id/branches`

- 源码：`src/routes/idea_ops.rs:747`
- 响应顶层键：`branches`、`message`、`status`
- `status` 取值：error / ok

### §150 GET `/api/idea/:id/findings`

- 源码：`src/routes/idea_ops.rs:758`
- 响应顶层键：`findings`、`message`、`status`
- `status` 取值：error / ok

### §151 GET / POST `/api/idea/:id/memory`

- **GET** `routes::api_idea_memory`（`src/routes/idea_ops.rs:769`）
  - 响应顶层键：`by_type`、`counts`、`entries`、`message`、`status`、`total`
  - `status` 取值：error / ok
- **POST** `routes::api_idea_memory_add`（`src/routes/idea_ops.rs:790`）
  - 读取的请求键：`concept_name`、`concept_type`、`confidence`、`content`
  - 响应顶层键：`id`、`message`、`status`
  - `status` 取值：error / ok

### §152 DELETE `/api/idea/:id/memory/:entry_id`

- 源码：`src/routes/idea_ops.rs:848`
- 响应顶层键：`message`、`status`
- `status` 取值：error / ok

### §153 GET `/api/ipc/tree`

- 源码：`src/routes/ipc.rs:340`
- 响应顶层键：`message`、`status`
- `status` 取值：error

### §154 GET `/api/ipc/:code/patents`

- 源码：`src/routes/ipc.rs:350`
- 响应顶层键：`code`、`count`、`message`、`patents`、`status`
- `status` 取值：error / ok

### §155 POST `/api/patents/import`

- 源码：`src/routes/settings.rs:1145`
- 请求体：`ImportRequest`（字段见上文类型表）
- 响应顶层键：`chunks`、`imported`、`message`、`status`
- `status` 取值：error / ok

### §156 POST `/api/patents/import-table`

- 源码：`src/routes/patent_import.rs:1464`
- 响应顶层键：`chunks`、`errors`、`filename`、`files_processed`、`filtered_out`、`imported`、`message`、`sample_numbers`、`skipped_empty`、`status`、`total_rows`
- `status` 取值：error / ok

### §157 GET / POST `/api/patents/sync-folder`

- **GET** `routes::api_get_patent_sync_folder`（`src/routes/patent_import.rs:3479`）
  - 响应顶层键：`archive_files`、`auto_interval_mins`、`collector_status`、`deduped_pair_files`、`detected_files`、`doc_files`、`exists`、`folder_path`、`free_disk_mb`、`ipc_prefix`、`job`、`last_at`、`last_summary`、`lightweight`、`resolved_path`、`status`、`table_files`、`validation_error`
  - `status` 取值：ok
- **POST** `routes::api_sync_patent_folder`（`src/routes/patent_import.rs:3682`）
  - 请求体：`SyncFolderRequest`（字段见上文类型表）
  - 响应顶层键：`already_running`、`auto_interval_mins`、`collector_status`、`deduped_pair_files`、`detected_files`、`folder_path`、`free_disk_mb`、`job`、`message`、`resolved_path`、`saved_only`、`started`、`status`
  - `status` 取值：error / ok

### §158 GET `/api/patents/sync-folder/progress`

- 源码：`src/routes/patent_import.rs:3586`
- 响应顶层键：`job`、`status`
- `status` 取值：ok

### §159 POST `/api/patents/sync-folder/cancel`

- 源码：`src/routes/patent_import.rs:3594`
- 响应顶层键：`cancelling`、`job`、`status`
- `status` 取值：ok

### §160 GET / POST `/api/patents/remote-sync`

- **GET** `routes::api_get_patent_remote_sync`（`src/routes/patent_remote_sync.rs:1856`）
  - 响应顶层键：`allow_private_lan`、`auto_interval_mins`、`free_disk_mb`、`ipc_prefix`、`job`、`last_at`、`last_summary`、`lightweight`、`mode`、`password_configured`、`status`、`token_configured`、`url`、`username`
  - `status` 取值：ok
- **POST** `routes::api_patent_remote_sync`（`src/routes/patent_remote_sync.rs:1938`）
  - 请求体：`RemoteSyncRequest`（字段见上文类型表）
  - 响应顶层键：`allow_private_lan`、`already_running`、`auto_interval_mins`、`deduped_pair_files`、`detected_files`、`job`、`message`、`mode`、`password_configured`、`pending_files`、`reachable`、`sample_files`、`saved`、`started`、`status`、`token_configured`、`total_size_mb`、`url`
  - `status` 取值：error / ok

### §161 GET `/api/patents/remote-sync/progress`

- 源码：`src/routes/patent_remote_sync.rs:1914`
- 响应顶层键：`job`、`status`
- `status` 取值：ok

### §162 POST `/api/patents/remote-sync/cancel`

- 源码：`src/routes/patent_remote_sync.rs:1922`
- 响应顶层键：`cancelling`、`job`、`status`
- `status` 取值：ok

### §164 POST `/api/patents/clip`

- 源码：`src/routes/cnipa_companion.rs:708`
- 请求体：`ClipPatentsRequest`（字段见上文类型表）
- 响应顶层键：`application_number`、`chunks`、`clipped_at`、`clipped_from`、`imported`、`message`、`saved`、`skipped`、`status`
- `status` 取值：error / ok

### §165 GET `/api/patents/cnipa-clipper.zip`

- 源码：`src/routes/cnipa_companion.rs:943`
- 响应顶层键：`message`、`status`
- `status` 取值：error

### §167 POST `/api/backup/check`

- 源码：`src/routes/settings.rs:2072`
- 读取的请求键：`path`
- 响应顶层键：`message`、`schema_version`、`size_bytes`、`status`、`valid_sqlite`
- `status` 取值：error / ok

### §168 GET / POST `/api/collections`

- **GET** `routes::api_list_collections`（`src/routes/collections.rs:36`）
  - 响应顶层键：`collections`、`created_at`、`description`、`error`、`id`、`name`、`patent_count`
- **POST** `routes::api_create_collection`（`src/routes/collections.rs:8`）
  - 读取的请求键：`description`、`name`
  - 响应顶层键：`error`、`id`、`name`、`status`
  - `status` 取值：ok

### §169 DELETE `/api/collections/:id`

- 源码：`src/routes/collections.rs:59`
- 响应顶层键：`error`、`status`
- `status` 取值：ok

### §170 GET `/api/collections/:id/patents`

- 源码：`src/routes/collections.rs:116`
- 响应顶层键：`error`、`patents`

### §171 POST `/api/collections/:id/add`

- 源码：`src/routes/collections.rs:71`
- 读取的请求键：`patent_id`
- 响应顶层键：`error`、`status`
- `status` 取值：ok

### §172 DELETE `/api/collections/:id/remove/:patent_id`

- 源码：`src/routes/collections.rs:102`
- 响应顶层键：`error`、`status`
- `status` 取值：ok

### §173 GET / POST `/api/patents/:id/tags`

- **GET** `routes::api_get_patent_tags`（`src/routes/collections.rs:158`）
  - 响应顶层键：`error`、`tags`
- **POST** `routes::api_add_tag`（`src/routes/collections.rs:128`）
  - 读取的请求键：`tag`
  - 响应顶层键：`error`、`status`
  - `status` 取值：ok

### §174 DELETE `/api/patents/:id/tags/:tag`

- 源码：`src/routes/collections.rs:146`
- 响应顶层键：`error`、`status`
- `status` 取值：ok

### §175 GET `/api/patents/:id/collections`

- 源码：`src/routes/collections.rs:185`
- 响应顶层键：`collection_ids`、`error`

### §176 GET `/api/tags`

- 源码：`src/routes/collections.rs:170`
- 响应顶层键：`count`、`error`、`tag`、`tags`

### §177 POST `/api/upload/compare`

- 源码：`src/routes/upload.rs:355`
- 响应顶层键：`analysis`、`content_length`、`doc_kind`、`error`、`file_count`、`file_name`、`file_type`、`files`、`success`

### §178 POST `/api/upload/ingest-local`

- 源码：`src/routes/upload.rs:817`
- 读取的请求键：`content`、`filename`
- 响应顶层键：`author`、`chunk_count`、`detail_url`、`doc_kind`、`error`、`id`、`keywords`、`patent_number`、`source`、`status`、`title`、`year`
- `status` 取值：error / ok

### §179 POST `/api/upload/extract`

- 源码：`src/routes/upload.rs:1221`
- 响应顶层键：`char_length`、`file_type`、`length`、`text`、`truncated`

### §180 POST `/api/upload/extract/stream`

- 源码：`src/routes/upload.rs:1442`
- 响应顶层键：`char_length`、`file_type`、`length`、`method`、`text`、`total_pages`、`truncated`

### §181 POST `/api/upload/pdf-store`

- 源码：`src/routes/upload.rs:290`
- 响应顶层键：`filename`、`message`、`size`、`status`、`url`
- `status` 取值：error / ok

### §182 GET `/api/patent/:id/numeral-check`

- 源码：`src/routes/patent.rs:495`
- 响应顶层键：`issue_count`、`issues`、`message`、`parts`、`passed`、`patent_id`、`patent_number`、`status`、`summary`、`total_numerals`
- `status` 取值：error / ok

### §183 POST `/api/ai/numeral-consistency-check`

- 源码：`src/routes/patent.rs:544`
- 读取的请求键：`claims_text`、`description_text`、`drawing_parts`
- 响应顶层键：`insufficient_input`、`issue_count`、`issues`、`message`、`parts`、`passed`、`resolved_patent_number`、`status`、`summary`、`total_numerals`
- `status` 取值：error / ok

## 已知缺口

- 1 条任意 JSON 端点**未抽取到请求键**（处理器可能完全不用请求体字段，或经共享 helper/嵌套结构读取）。
- 响应只列顶层键：嵌套对象的内部键、数组元素结构、以及动态拼接的键未展开。
- 不覆盖：鉴权要求、速率限制、错误码语义。这些属于运行时行为，见 `docs/API.md` 与对应源码。
