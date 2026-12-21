//! 模块职责：专利详情查询、全文/附图富化（SerpAPI + 免费直抓 + PDF 真实附图提取）、图片代理与法律状态/引文图谱路由。
//! 上游调用者：`src/common.rs` (`build_router_with_token`) 及前端 `templates/patent_detail.html`、`search.html`、`compare.html`。
//! 模块专属禁区：严禁把 `pdf_url` 非空当作已有附图而跳过附图提取；严禁把整本 PDF 全页转图或用 PDF iframe 冒充专利附图；图片代理严禁硬编码 `.no_proxy()` 或绕过 `validate_patent_image_url` 白名单。

use super::{efld, AppState};
use crate::patent::*;
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

pub async fn api_fetch_patent(
    State(s): State<AppState>,
    Json(req): Json<FetchPatentRequest>,
) -> Json<serde_json::Value> {
    let src = req.source.as_deref().unwrap_or("epo");
    match fetch_patent(&req.patent_number, src).await {
        Ok(p) => {
            let db = s.db.clone();
            let p_clone = p.clone();
            let _ = tokio::task::spawn_blocking(move || match db.insert_patent(&p_clone) {
                Ok(id) => crate::db::vector::try_compute_and_save_embedding(
                    &db,
                    &id,
                    &format!("{} {}", p_clone.title, p_clone.abstract_text),
                ),
                Err(e) => tracing::warn!("Failed to cache patent {}: {}", p_clone.patent_number, e),
            })
            .await;
            Json(json!({"status":"ok","patent":p}))
        }
        Err(e) => Json(json!({"status":"error","message":e.to_string()})),
    }
}

pub async fn api_enrich_patent(
    Path(id): Path<String>,
    State(s): State<AppState>,
) -> Json<serde_json::Value> {
    println!("[ENRICH] patent id={}", id);
    let db = s.db.clone();
    let id_for_get = id.clone();
    let patent = match tokio::task::spawn_blocking(move || db.get_patent(&id_for_get)).await {
        Ok(Ok(Some(p))) => p,
        _ => return Json(json!({"status":"error","message":"Patent not found"})),
    };
    // Only skip if we have claims AND real extracted/fetched images already
    let has_images = patent.images.len() > 5;
    let is_cn = patent.country == "CN" || patent.patent_number.starts_with("CN");
    // For CN patents, force re-fetch if existing content has no CJK characters (was fetched in English)
    let cn_needs_refetch = is_cn
        && patent.claims.len() > 50
        && !patent
            .claims
            .chars()
            .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c));
    if patent.claims.len() > 50 && has_images && !cn_needs_refetch {
        return Json(json!({"status":"ok","message":"Already enriched","patent":patent}));
    }
    if patent.claims.len() > 50
        && !has_images
        && !cn_needs_refetch
        && !patent.pdf_url.trim().is_empty()
    {
        if let Ok(drawings) =
            crate::pdf_drawings::fetch_and_extract_drawings_from_pdf_url(&patent.pdf_url).await
        {
            if !drawings.is_empty() {
                let mut updated = patent.clone();
                if let Some(norm_pdf) =
                    crate::pdf_drawings::normalize_patent_pdf_url(&updated.pdf_url)
                {
                    updated.pdf_url = norm_pdf;
                }
                let data_urls: Vec<String> = drawings.into_iter().map(|d| d.data_url).collect();
                updated.images = serde_json::to_string(&data_urls).unwrap_or_else(|_| "[]".into());
                let db = s.db.clone();
                let updated_save = updated.clone();
                let _ = tokio::task::spawn_blocking(move || db.insert_patent(&updated_save)).await;
                return Json(json!({"status":"ok","patent":updated}));
            }
        }
    }

    let api_key = s
        .config
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .next_serpapi_key();
    let Some(ref api_key) = api_key else {
        return Json(json!({
            "status": "error",
            "message": "SERPAPI_KEY not configured",
            "patent": patent
        }));
    };

    let lang = if patent.country == "CN" || patent.patent_number.starts_with("CN") {
        "zh"
    } else {
        "en"
    };
    let patent_id_param = format!("patent/{}/{}", patent.patent_number, lang);
    let url = format!(
        "https://serpapi.com/search.json?engine=google_patents_details&patent_id={}&api_key={}",
        urlencoding::encode(&patent_id_param),
        api_key
    );
    println!("[ENRICH] Fetching details for {}", patent.patent_number);
    let client = crate::common::build_upstream_client();
    match client.get(&url).send().await {
        Ok(resp) => {
            if let Ok(body) = resp.text().await {
                println!("[ENRICH] Response len={}", body.len());
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
                    if let Some(err) = json.get("error") {
                        return Json(
                            json!({"status":"error","message":format!("SerpAPI: {}", err)}),
                        );
                    }
                    let fetched_title = json["title"].as_str().unwrap_or("").to_string();
                    let abstract_text = json["abstract"].as_str().unwrap_or("").to_string();
                    let claims_arr = json["claims"].as_array();
                    let claims = claims_arr
                        .map(|a| {
                            a.iter()
                                .filter_map(|v| v.as_str())
                                .collect::<Vec<_>>()
                                .join("\n\n")
                        })
                        .unwrap_or_default();
                    let mut description = json["description"].as_str().unwrap_or("").to_string();
                    // SerpAPI returns description_link for long patents - try to fetch it
                    if description.is_empty() {
                        if let Some(desc_link) = json["description_link"].as_str() {
                            println!("[ENRICH] Fetching description from link: {}", desc_link);
                            if let Ok(desc_resp) = client
                                .get(desc_link)
                                .header("User-Agent", "Mozilla/5.0")
                                .send()
                                .await
                            {
                                if let Ok(desc_text) = desc_resp.text().await {
                                    // The link returns HTML, extract text content
                                    let clean = desc_text
                                        .replace("<br>", "\n")
                                        .replace("<br/>", "\n")
                                        .replace("<p>", "\n")
                                        .replace("</p>", "\n");
                                    // Strip remaining HTML tags
                                    static HTML_TAG_REGEX: std::sync::OnceLock<
                                        Result<regex::Regex, regex::Error>,
                                    > = std::sync::OnceLock::new();
                                    let re = match HTML_TAG_REGEX
                                        .get_or_init(|| regex::Regex::new(r"<[^>]+>"))
                                        .as_ref()
                                    {
                                        Ok(regex) => regex,
                                        Err(error) => {
                                            tracing::error!(
                                                error = %error,
                                                "Failed to initialize patent description HTML regex"
                                            );
                                            return Json(json!({
                                                "status":"error",
                                                "message":"Failed to process patent description"
                                            }));
                                        }
                                    };
                                    description = re.replace_all(&clean, "").trim().to_string();
                                    println!("[ENRICH] Got description len={}", description.len());
                                }
                            }
                        }
                    }
                    let ipc_codes = json["classifications"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|v| {
                                    // Handle both string and object formats
                                    v.as_str()
                                        .map(|s| s.to_string())
                                        .or_else(|| v["code"].as_str().map(|s| s.to_string()))
                                })
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default();
                    let family_id = json["family_id"].as_str().map(|s| s.to_string());
                    let mut updated = patent.clone();
                    // CN 专利：详情端点以 lang=zh 抓取，返回的 title 才是中文原文。
                    // 搜索阶段落库的 title 常是 Google 英文翻译版，此处若详情返回的 title
                    // 含 CJK 则用它覆盖（含 CJK 才覆盖，避免英文 title 反向顶掉中文）。
                    if !fetched_title.is_empty()
                        && fetched_title
                            .chars()
                            .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
                    {
                        updated.title = fetched_title;
                    }
                    if !abstract_text.is_empty() {
                        updated.abstract_text = abstract_text;
                    }
                    if !claims.is_empty() {
                        updated.claims = claims;
                    }
                    if !description.is_empty() {
                        updated.description = description;
                    }
                    if !ipc_codes.is_empty() {
                        updated.ipc_codes = ipc_codes;
                    }
                    if family_id.is_some() {
                        updated.family_id = family_id;
                    }
                    let parsed_events = parse_google_patents_legal_events(&json);
                    if !parsed_events.is_empty() {
                        let (_, _, summary) = map_google_patents_events_to_status(&parsed_events);
                        if !summary.is_empty() {
                            updated.legal_status = summary;
                        }
                    } else if let Some(raw_status) = json["legal_status"]
                        .as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                    {
                        let normalized =
                            crate::search::providers::epo_ops::LegalStatus::from_str_lossy(
                                raw_status,
                            );
                        updated.legal_status = if normalized
                            != crate::search::providers::epo_ops::LegalStatus::Unknown
                        {
                            format!(
                                "{} — {}",
                                legal_status_cn_label(normalized, raw_status),
                                raw_status
                            )
                        } else {
                            raw_status.to_string()
                        };
                    }
                    // Extract images
                    if let Some(images) = json["images"].as_array() {
                        let img_urls: Vec<&str> =
                            images.iter().filter_map(|v| v.as_str()).collect();
                        if !img_urls.is_empty() {
                            updated.images = serde_json::to_string(&img_urls).unwrap_or_default();
                        }
                    }
                    // Extract PDF URL
                    if let Some(pdf) = json["pdf"].as_str() {
                        updated.pdf_url = crate::pdf_drawings::normalize_patent_pdf_url(pdf)
                            .unwrap_or_else(|| pdf.to_string());
                    } else if let Some(norm_pdf) =
                        crate::pdf_drawings::normalize_patent_pdf_url(&updated.pdf_url)
                    {
                        updated.pdf_url = norm_pdf;
                    }
                    // 若 SerpAPI 未返回单张附图但有 PDF 链接，从 PDF 中提取真实单张附图
                    if updated.images.len() <= 5 && !updated.pdf_url.is_empty() {
                        if let Ok(drawings) =
                            crate::pdf_drawings::fetch_and_extract_drawings_from_pdf_url(
                                &updated.pdf_url,
                            )
                            .await
                        {
                            if !drawings.is_empty() {
                                let data_urls: Vec<String> =
                                    drawings.into_iter().map(|d| d.data_url).collect();
                                updated.images = serde_json::to_string(&data_urls)
                                    .unwrap_or_else(|_| "[]".into());
                            }
                        }
                    }
                    let db = s.db.clone();
                    let updated_save = updated.clone();
                    let _ = tokio::task::spawn_blocking(move || {
                        match db.insert_patent(&updated_save) {
                            Ok(id) => crate::db::vector::try_compute_and_save_embedding(
                                &db,
                                &id,
                                &format!("{} {}", updated_save.title, updated_save.abstract_text),
                            ),
                            Err(e) => tracing::warn!(
                                "Failed to save enriched patent {}: {}",
                                updated_save.patent_number,
                                e
                            ),
                        }
                    })
                    .await;
                    println!(
                        "[ENRICH] Updated patent {} with claims_len={} desc_len={}",
                        updated.patent_number,
                        updated.claims.len(),
                        updated.description.len()
                    );
                    return Json(json!({"status":"ok","patent":updated}));
                }
            }
        }
        Err(e) => {
            let safe_err = e.to_string().replace(api_key.as_str(), "***");
            println!("[ENRICH] Request error: {}", safe_err);
        }
    }
    Json(json!({"status":"error","message":"Failed to fetch patent details"}))
}

/// Free patent detail fetch from Google Patents (no API key, no VPN needed)
///
/// MB2: 实际逻辑委托给 [`crate::search::enrichment::enrich_patent_free`]，
/// 本函数只做 HTTP 响应格式转换。冷却表共用、HTML 解析唯一出处均在 enrichment 模块。
pub async fn api_enrich_patent_free(
    Path(id): Path<String>,
    State(s): State<AppState>,
) -> Json<serde_json::Value> {
    println!("[ENRICH-FREE] patent id={}", id);
    let result = crate::search::enrichment::enrich_patent_free(&s.db, &id).await;
    match result {
        crate::search::enrichment::EnrichResult::AlreadyEnriched => {
            let db = s.db.clone();
            match tokio::task::spawn_blocking(move || db.get_patent(&id)).await {
                Ok(Ok(Some(p))) => {
                    Json(json!({"status":"ok","message":"Already enriched","patent":p}))
                }
                _ => Json(json!({"status":"ok","message":"Already enriched"})),
            }
        }
        crate::search::enrichment::EnrichResult::Enriched { .. } => {
            let db = s.db.clone();
            match tokio::task::spawn_blocking(move || db.get_patent(&id)).await {
                Ok(Ok(Some(p))) => Json(json!({"status":"ok","patent":p})),
                _ => Json(
                    json!({"status":"ok","message":"Enriched but patent not found on re-read"}),
                ),
            }
        }
        crate::search::enrichment::EnrichResult::CooldownSkipped { remaining_secs } => {
            Json(json!({
                "status": "cooldown",
                "message": format!("Source in cooldown, {remaining_secs}s remaining"),
                "remaining_secs": remaining_secs,
            }))
        }
        crate::search::enrichment::EnrichResult::Failed { reason } => {
            Json(json!({"status":"error","message":reason}))
        }
        crate::search::enrichment::EnrichResult::NotFound => {
            Json(json!({"status":"error","message":"Patent not found"}))
        }
    }
}

/// POST /api/patent/:id/extract-pdf-drawings
///
/// 从该专利关联的官方 PDF 文档（`pdf_url`）中提取真实的单张专利附图（Image XObjects 或说明书附图专属页），
/// 过滤印章、条形码及纯文字页，落库更新 `patent.images` 并返回单张附图列表。
pub async fn api_extract_patent_pdf_drawings(
    Path(id): Path<String>,
    State(s): State<AppState>,
) -> Json<serde_json::Value> {
    let db = s.db.clone();
    let patent = match tokio::task::spawn_blocking(move || db.get_patent(&id)).await {
        Ok(Ok(Some(p))) => p,
        _ => return Json(json!({"status":"error","message":"Patent not found"})),
    };

    if patent.pdf_url.trim().is_empty() {
        return Json(json!({
            "status": "error",
            "message": "该专利尚无原始 PDF 链接，请先点击「加载全文」获取"
        }));
    }

    match crate::pdf_drawings::fetch_and_extract_drawings_from_pdf_url(&patent.pdf_url).await {
        Ok(drawings) => {
            if drawings.is_empty() {
                return Json(json!({
                    "status": "ok",
                    "count": 0,
                    "images": [],
                    "message": "PDF 中未检出符合尺寸规范的独立专利附图"
                }));
            }
            let data_urls: Vec<String> = drawings.iter().map(|d| d.data_url.clone()).collect();
            let mut updated = patent.clone();
            if let Some(norm_pdf) = crate::pdf_drawings::normalize_patent_pdf_url(&updated.pdf_url)
            {
                updated.pdf_url = norm_pdf;
            }
            updated.images = serde_json::to_string(&data_urls).unwrap_or_else(|_| "[]".into());
            let db = s.db.clone();
            let updated_save = updated.clone();
            let _ = tokio::task::spawn_blocking(move || db.insert_patent(&updated_save)).await;
            Json(json!({
                "status": "ok",
                "count": data_urls.len(),
                "images": data_urls,
                "pdf_url": updated.pdf_url,
            }))
        }
        Err(e) => Json(json!({
            "status": "error",
            "message": e
        })),
    }
}

static LAST_BACKFILL_STATUS: std::sync::OnceLock<
    std::sync::Mutex<HashMap<usize, serde_json::Value>>,
> = std::sync::OnceLock::new();

fn backfill_status_cache() -> &'static std::sync::Mutex<HashMap<usize, serde_json::Value>> {
    LAST_BACKFILL_STATUS.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

fn bulk_write_busy_backfill_status(db_ptr: usize) -> serde_json::Value {
    let cached = backfill_status_cache()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&db_ptr)
        .cloned();
    let mut payload = cached.unwrap_or_else(|| json!({}));
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("status".to_string(), json!("busy"));
        obj.insert("bulk_write_active".to_string(), json!(true));
        obj.insert("stale".to_string(), json!(true));
        obj.insert(
            "message".to_string(),
            json!("后台批量导库进行中，已暂停全表进度扫描以避免阻塞，完成后自动恢复"),
        );
    }
    payload
}

/// GET /api/patents/backfill-status — 查询存量专利向量 (`char-tfidf-v2`) 与分块 (`patent_chunks`) 覆盖进度
pub async fn api_patents_backfill_status(State(s): State<AppState>) -> Json<serde_json::Value> {
    let db_ptr = Arc::as_ptr(&s.db) as usize;
    if s.db.is_bulk_write_active() {
        return Json(bulk_write_busy_backfill_status(db_ptr));
    }
    let db = s.db.clone();
    match tokio::task::spawn_blocking(move || db.get_backfill_index_status()).await {
        Ok(Ok(val)) => {
            backfill_status_cache()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(db_ptr, val.clone());
            Json(val)
        }
        Ok(Err(e)) => Json(json!({"status": "error", "message": e.to_string()})),
        Err(e) => Json(json!({"status": "error", "message": format!("task join error: {e}")})),
    }
}

/// POST /api/patents/backfill-index — 按批可断点回填存量专利的向量与分块索引
pub async fn api_patents_backfill_index(
    State(s): State<AppState>,
    body: Option<Json<serde_json::Value>>,
) -> Json<serde_json::Value> {
    if s.db.is_bulk_write_active() {
        return Json(json!({
            "status": "busy",
            "bulk_write_active": true,
            "processed": 0,
            "done": false,
            "message": "后台批量导库进行中，已暂缓向量与分块回填，请待导库结束后继续"
        }));
    }
    let batch_size = body
        .as_ref()
        .and_then(|b| b.get("batch_size"))
        .and_then(|v| v.as_u64())
        .unwrap_or(100) as usize;
    let db = s.db.clone();
    match tokio::task::spawn_blocking(move || db.backfill_embeddings_and_chunks_batch(batch_size))
        .await
    {
        Ok(Ok(val)) => Json(val),
        Ok(Err(e)) => Json(json!({"status": "error", "message": e.to_string()})),
        Err(e) => Json(json!({"status": "error", "message": format!("task join error: {e}")})),
    }
}

/// GET /api/patent/:id/numeral-check — 专利详情页 V-RAG 附图标号索引与一致性静态核查（v0.9.66）
pub async fn api_patent_numeral_check(
    Path(id): Path<String>,
    State(s): State<AppState>,
) -> Json<serde_json::Value> {
    let db = s.db.clone();
    let patent_opt = match tokio::task::spawn_blocking(move || db.get_patent(&id)).await {
        Ok(Ok(p)) => p,
        Ok(Err(_)) | Err(_) => None,
    };
    let Some(patent) = patent_opt else {
        return Json(json!({"status": "error", "message": "Patent not found"}));
    };
    let report = crate::ai::strategy_arbitration::part_topology::check_numeral_consistency(
        &patent.claims,
        &patent.description,
        None,
    );
    Json(json!({
        "status": "ok",
        "patent_id": patent.id,
        "patent_number": patent.patent_number,
        "passed": report.passed,
        "total_numerals": report.total_numerals,
        "issue_count": report.issue_count,
        "summary": report.summary,
        "parts": report.parts,
        "issues": report.issues,
    }))
}

/// 尝试将单行专利号或本地内部 ID 解析为本地库专利记录（用于 OA 工具栏直接填专利号）
fn try_resolve_patent_ref(db: &crate::db::Database, raw: &str) -> Option<crate::patent::Patent> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.contains('\n')
        || trimmed.chars().count() > 64
        || trimmed.contains('。')
        || trimmed.contains('；')
        || trimmed.contains('，')
    {
        return None;
    }
    db.find_patent_by_number(trimmed)
        .ok()
        .flatten()
        .or_else(|| db.get_patent(trimmed).ok().flatten())
}

/// POST /api/ai/numeral-consistency-check — 交底书 / 权利要求 / 附图标号一致性静态核查（v0.9.66，v0.9.70 支持专利号自动加载全文与 0 标号防误绿）
pub async fn api_ai_numeral_consistency_check(
    State(s): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let raw_claims = req
        .get("claims_text")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let raw_desc = req
        .get("description_text")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if raw_claims.trim().is_empty() && raw_desc.trim().is_empty() {
        return Json(json!({
            "status": "error",
            "message": "请至少提供权利要求文本（claims_text）或说明书/交底书正文（description_text）"
        }));
    }

    let mut claims_text = raw_claims.to_string();
    let mut description_text = raw_desc.to_string();
    let mut resolved_patent_number: Option<String> = None;

    if let Some(p) = try_resolve_patent_ref(&s.db, raw_desc) {
        resolved_patent_number = Some(p.patent_number.clone());
        description_text = if !p.description.trim().is_empty() {
            p.description.clone()
        } else {
            p.abstract_text.clone()
        };
        if claims_text.trim().is_empty() || claims_text.trim().eq_ignore_ascii_case(raw_desc.trim())
        {
            claims_text = p.claims.clone();
        }
    } else if let Some(p) = try_resolve_patent_ref(&s.db, raw_claims) {
        resolved_patent_number = Some(p.patent_number.clone());
        claims_text = p.claims.clone();
        if description_text.trim().is_empty() {
            description_text = if !p.description.trim().is_empty() {
                p.description.clone()
            } else {
                p.abstract_text.clone()
            };
        }
    }

    let drawing_parts: Option<Vec<crate::ai::strategy_arbitration::part_topology::PartDesignator>> =
        req.get("drawing_parts")
            .and_then(|v| serde_json::from_value(v.clone()).ok());
    let report = crate::ai::strategy_arbitration::part_topology::check_numeral_consistency(
        &claims_text,
        &description_text,
        drawing_parts.as_deref(),
    );

    // 负面防误绿守卫：未识别到任何附图标号时不得返回 passed=true 绿标
    let insufficient_input = report.total_numerals == 0;
    let passed = if insufficient_input {
        false
    } else {
        report.passed
    };
    let summary = if insufficient_input {
        if let Some(ref pn) = resolved_patent_number {
            format!(
                "已自动加载本地专利 {} 全文，但未在权利要求/说明书中提取到附图标号（如“阀体10”“腔室(2)”），请检查该专利文本是否完整收录或手动粘贴含标号正文。",
                pn
            )
        } else {
            "未在输入文本中识别到任何附图标号（如“阀体10”“腔室(2)”等）。若您仅填写了未收录本地库的专利号，请先点击「🔍 查询」联网获取全文，或粘贴含附图标号的权利要求/说明书正文后再核查。".to_string()
        }
    } else if let Some(ref pn) = resolved_patent_number {
        format!("已自动加载本地专利 {} 全文。{}", pn, report.summary)
    } else {
        report.summary
    };

    Json(json!({
        "status": "ok",
        "passed": passed,
        "insufficient_input": insufficient_input,
        "resolved_patent_number": resolved_patent_number,
        "total_numerals": report.total_numerals,
        "issue_count": report.issue_count,
        "summary": summary,
        "parts": report.parts,
        "issues": report.issues,
    }))
}

/// Optional query param `?fetch=true` triggers online fetch if not found locally
pub async fn api_patent_lookup(
    Path(patent_number): Path<String>,
    State(s): State<AppState>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Json<serde_json::Value> {
    let auto_fetch = params.get("fetch").is_some_and(|v| v == "true");

    // Try normalized search first, then exact match as fallback
    let db_lookup = s.db.clone();
    let pn_lookup = patent_number.clone();
    let result = tokio::task::spawn_blocking(move || {
        db_lookup
            .find_patent_by_number(&pn_lookup)
            .ok()
            .flatten()
            .or_else(|| db_lookup.get_patent(&pn_lookup).ok().flatten())
    })
    .await
    .ok()
    .flatten();

    if let Some(p) = result {
        return Json(json!({
            "status": "ok",
            "patent": {
                "patent_number": p.patent_number,
                "title": p.title,
                "abstract_text": p.abstract_text,
                "description": p.description,
                "claims": p.claims,
                "applicant": p.applicant,
                "inventor": p.inventor,
            }
        }));
    }

    // Auto-fetch from online if requested
    if auto_fetch {
        match fetch_patent(&patent_number, "epo").await {
            Ok(p) => {
                let db_save = s.db.clone();
                let pn_refetch = patent_number.clone();
                let cached = tokio::task::spawn_blocking(move || {
                    let pn = p.patent_number.clone();
                    match db_save.insert_patent(&p) {
                        Ok(id) => crate::db::vector::try_compute_and_save_embedding(
                            &db_save,
                            &id,
                            &format!("{} {}", p.title, p.abstract_text),
                        ),
                        Err(e) => tracing::warn!("Failed to cache patent {}: {}", pn, e),
                    }
                    db_save.find_patent_by_number(&pn_refetch).ok().flatten()
                })
                .await
                .ok()
                .flatten();
                if let Some(fp) = cached {
                    return Json(json!({
                        "status": "ok",
                        "patent": {
                            "patent_number": fp.patent_number,
                            "title": fp.title,
                            "abstract_text": fp.abstract_text,
                            "description": fp.description,
                            "claims": fp.claims,
                            "applicant": fp.applicant,
                            "inventor": fp.inventor,
                        }
                    }));
                }
            }
            Err(e) => {
                return Json(json!({
                    "status": "error",
                    "message": format!("本地未找到，在线抓取也失败: {}", e)
                }));
            }
        }
    }

    Json(json!({"status": "error", "message": "Patent not found in local DB"}))
}

#[derive(Debug, Deserialize)]
pub struct ResolveTitlesRequest {
    pub patents: Vec<ResolveTitleItem>,
}

#[derive(Debug, Deserialize)]
pub struct ResolveTitleItem {
    pub id: String,
    pub patent_number: Option<String>,
}

/// 批量为 CN 专利补齐中文标题（优先查本地库，库中无则异步拉取详情并回写库）
pub async fn api_resolve_chinese_titles(
    State(s): State<AppState>,
    Json(req): Json<ResolveTitlesRequest>,
) -> Json<serde_json::Value> {
    let api_key_opt = s
        .config
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .next_serpapi_key();

    // 限制单批最多 15 个，防止突发流量
    let items: Vec<ResolveTitleItem> = req.patents.into_iter().take(15).collect();
    let db_titles = s.db.clone();
    let (mut resolved_titles, need_fetch) = tokio::task::spawn_blocking(move || {
        let mut resolved: HashMap<String, String> = HashMap::new();
        let mut pending: Vec<(String, String)> = Vec::new();
        for item in items {
            let existing = db_titles.get_patent(&item.id).ok().flatten();
            if let Some(ref p) = existing {
                if p.title
                    .chars()
                    .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
                {
                    resolved.insert(item.id.clone(), p.title.clone());
                    continue;
                }
            }
            let pn = item
                .patent_number
                .or_else(|| existing.map(|p| p.patent_number));
            if let Some(pn) = pn {
                if pn.to_uppercase().starts_with("CN") {
                    pending.push((item.id, pn));
                }
            }
        }
        (resolved, pending)
    })
    .await
    .unwrap_or_default();

    // 2. 针对库中缺失中文标题的项，若配置了 SerpAPI Key 则并发拉取详情中的中文标题
    if let Some(ref api_key) = api_key_opt {
        if !need_fetch.is_empty() {
            let client = crate::common::build_upstream_client();
            let mut tasks = Vec::new();
            for (id, pn) in need_fetch {
                let client = client.clone();
                let api_key = api_key.clone();
                tasks.push(tokio::spawn(async move {
                    let patent_id_param = format!("patent/{}/zh", pn);
                    let url = format!(
                        "https://serpapi.com/search.json?engine=google_patents_details&patent_id={}&api_key={}",
                        urlencoding::encode(&patent_id_param),
                        api_key
                    );
                    if let Ok(resp) = client.get(&url).send().await {
                        if let Ok(body) = resp.text().await {
                            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
                                if let Some(title) = json["title"].as_str() {
                                    if title
                                        .chars()
                                        .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
                                    {
                                        return Some((id, title.to_string()));
                                    }
                                }
                            }
                        }
                    }
                    None
                }));
            }

            let mut updates: Vec<(String, String)> = Vec::new();
            for task in tasks {
                if let Ok(Some((id, chinese_title))) = task.await {
                    resolved_titles.insert(id.clone(), chinese_title.clone());
                    updates.push((id, chinese_title));
                }
            }
            if !updates.is_empty() {
                let db_upd = s.db.clone();
                let _ = tokio::task::spawn_blocking(move || {
                    for (id, title) in updates {
                        let _ = db_upd.update_patent_title(&id, &title);
                    }
                })
                .await;
            }
        }
    }

    Json(json!({
        "status": "ok",
        "titles": resolved_titles
    }))
}

/// POST /api/patent/lookup-or-fetch — 先查本地库，找不到则在线抓取并缓存
/// Lookup locally first, then fetch from online sources and cache
pub async fn api_patent_lookup_and_fetch(
    State(s): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let patent_number = req["patent_number"].as_str().unwrap_or("").trim();
    if patent_number.is_empty() {
        return Json(json!({"status": "error", "message": "请输入专利号"}));
    }

    // 1. Try local DB with normalized search
    let db_local = s.db.clone();
    let pn_local = patent_number.to_string();
    let local = tokio::task::spawn_blocking(move || {
        db_local
            .find_patent_by_number(&pn_local)
            .ok()
            .flatten()
            .or_else(|| db_local.get_patent(&pn_local).ok().flatten())
    })
    .await
    .ok()
    .flatten();

    if let Some(p) = local {
        return Json(json!({
            "status": "ok",
            "source": "local",
            "patent": {
                "patent_number": p.patent_number,
                "title": p.title,
                "abstract_text": p.abstract_text,
                "description": p.description,
                "claims": p.claims,
                "applicant": p.applicant,
                "inventor": p.inventor,
            }
        }));
    }

    // 2. Fetch from EPO online
    match fetch_patent(patent_number, "epo").await {
        Ok(p) => {
            let db_save = s.db.clone();
            let pn_refetch = patent_number.to_string();
            let p_for_save = p.clone();
            let cached = tokio::task::spawn_blocking(move || {
                let pn = p_for_save.patent_number.clone();
                match db_save.insert_patent(&p_for_save) {
                    Ok(id) => crate::db::vector::try_compute_and_save_embedding(
                        &db_save,
                        &id,
                        &format!("{} {}", p_for_save.title, p_for_save.abstract_text),
                    ),
                    Err(e) => tracing::warn!("Failed to cache fetched patent {}: {}", pn, e),
                }
                db_save.find_patent_by_number(&pn_refetch).ok().flatten()
            })
            .await
            .ok()
            .flatten();
            // Try enriched lookup after caching
            if let Some(fp) = cached {
                return Json(json!({
                    "status": "ok",
                    "source": "online",
                    "patent": {
                        "patent_number": fp.patent_number,
                        "title": fp.title,
                        "abstract_text": fp.abstract_text,
                        "description": fp.description,
                        "claims": fp.claims,
                        "applicant": fp.applicant,
                        "inventor": fp.inventor,
                    }
                }));
            }
            // Return the raw fetched data even if caching failed
            Json(json!({
                "status": "ok",
                "source": "online",
                "patent": {
                    "patent_number": p.patent_number,
                    "title": p.title,
                    "abstract_text": p.abstract_text,
                    "description": p.description,
                    "claims": p.claims,
                    "applicant": p.applicant,
                    "inventor": p.inventor,
                }
            }))
        }
        Err(e) => Json(json!({
            "status": "error",
            "message": format!("在线抓取失败: {}", e)
        })),
    }
}

fn normalize_patent_no_for_dedup(raw: &str) -> String {
    raw.trim()
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

fn extract_primary_ipc_subclass(ipc_codes: &str) -> Option<String> {
    ipc_codes
        .split([',', ';', '，', '；', '\n', ' '])
        .map(|s| s.trim())
        .find(|s| s.len() >= 4 && s.chars().next().is_some_and(|c| c.is_ascii_alphabetic()))
        .map(|s| s.chars().take(4).collect::<String>().to_uppercase())
}

fn find_local_similar_patents(
    db: &crate::db::Database,
    patent: &Patent,
    limit: usize,
) -> Vec<serde_json::Value> {
    let norm_self = normalize_patent_no_for_dedup(&patent.patent_number);
    let query_words = crate::search::relevance::extract_query_words(&patent.title);
    let lower_words: Vec<String> = query_words
        .iter()
        .map(|w| w.trim().to_lowercase())
        .filter(|w| w.chars().count() >= 2)
        .collect();
    let ipc_prefix = extract_primary_ipc_subclass(&patent.ipc_codes);

    struct LocalCand {
        id: String,
        patent_number: String,
        title: String,
        abstract_text: String,
        applicant: String,
        filing_date: String,
        country: String,
        ipc_codes: String,
        score: f64,
    }

    let mut by_key: std::collections::HashMap<String, LocalCand> = std::collections::HashMap::new();

    let mut consider = |id: String,
                        patent_number: String,
                        title: String,
                        abstract_text: String,
                        applicant: String,
                        filing_date: String,
                        country: String,
                        ipc_codes: String,
                        ipc_hit: bool| {
        if id == patent.id {
            return;
        }
        let norm_pn = normalize_patent_no_for_dedup(&patent_number);
        if !norm_self.is_empty() && norm_pn == norm_self {
            return;
        }
        let title_lower = title.to_lowercase();
        let abs_lower = abstract_text.to_lowercase();
        let mut score = 0.0_f64;
        for w in &lower_words {
            if title_lower.contains(w) {
                score += 3.0;
            } else if abs_lower.contains(w) {
                score += 1.0;
            }
        }
        if ipc_hit
            || ipc_prefix
                .as_deref()
                .is_some_and(|pref| ipc_codes.to_uppercase().contains(pref))
        {
            score += 2.5;
        }
        if score <= 0.0 {
            return;
        }

        let key = if norm_pn.is_empty() {
            id.clone()
        } else {
            norm_pn
        };
        let replace = match by_key.get(&key) {
            None => true,
            Some(prev) => {
                score > prev.score
                    || ((score - prev.score).abs() < f64::EPSILON
                        && !applicant.trim().is_empty()
                        && prev.applicant.trim().is_empty())
            }
        };
        if replace {
            by_key.insert(
                key,
                LocalCand {
                    id,
                    patent_number,
                    title,
                    abstract_text,
                    applicant,
                    filing_date,
                    country,
                    ipc_codes,
                    score,
                },
            );
        }
    };

    if !patent.title.trim().is_empty() {
        if let Ok((rows, _)) = db.search_like(&patent.title, None, None, None, 1, 25) {
            for r in rows {
                consider(
                    r.id,
                    r.patent_number,
                    r.title,
                    r.abstract_text,
                    r.applicant,
                    r.filing_date,
                    r.country,
                    String::new(),
                    false,
                );
            }
        }
    }

    if let Some(ref pref) = ipc_prefix {
        if let Ok(rows) = db.search_by_ipc(pref) {
            for v in rows {
                let id = v["id"].as_str().unwrap_or("").to_string();
                if id.is_empty() {
                    continue;
                }
                consider(
                    id,
                    v["patent_number"].as_str().unwrap_or("").to_string(),
                    v["title"].as_str().unwrap_or("").to_string(),
                    v["abstract_text"].as_str().unwrap_or("").to_string(),
                    v["applicant"].as_str().unwrap_or("").to_string(),
                    v["filing_date"].as_str().unwrap_or("").to_string(),
                    v["country"].as_str().unwrap_or("").to_string(),
                    v["ipc_codes"].as_str().unwrap_or("").to_string(),
                    true,
                );
            }
        }
    }

    let mut ranked: Vec<LocalCand> = by_key.into_values().collect();
    ranked.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.filing_date.cmp(&a.filing_date))
            .then_with(|| a.patent_number.cmp(&b.patent_number))
    });

    ranked
        .into_iter()
        .take(limit)
        .map(|c| {
            json!({
                "id": c.id,
                "patent_number": c.patent_number,
                "title": c.title,
                "abstract_text": c.abstract_text,
                "applicant": c.applicant,
                "filing_date": c.filing_date,
                "country": c.country,
                "ipc_codes": c.ipc_codes,
                "similarity_score": (c.score * 10.0).round() / 10.0,
            })
        })
        .collect()
}

pub async fn api_recommend_similar(
    Path(id): Path<String>,
    State(s): State<AppState>,
) -> Json<serde_json::Value> {
    let db = s.db.clone();
    let id_clone = id.clone();
    let local_res = tokio::task::spawn_blocking(move || {
        let patent = match db.get_patent(&id_clone) {
            Ok(Some(p)) => p,
            _ => return None,
        };
        // 1) 本地库优先：毫秒级召回同技术词 + 同 IPC 小类相似专利，彻底消除每次打开详情页 40~60s 阻塞与外网配额消耗
        let similar = find_local_similar_patents(&db, &patent, 5);
        Some((patent, similar))
    })
    .await
    .ok()
    .flatten();

    let (patent, mut similar) = match local_res {
        Some(res) => res,
        None => return Json(json!({"error": "专利不存在"})),
    };

    if similar.len() >= 3 {
        return Json(json!({ "similar": similar, "source": "local" }));
    }

    // 2) 本地库稀疏（< 3 条）时，有限时（≤ 10s）在线补全，并按 ID + 规范化公开号双重去重排除自身
    let extracted = crate::search::relevance::extract_query_words(&patent.title);
    let query = if !extracted.is_empty() {
        extracted.into_iter().take(4).collect::<Vec<_>>().join(" ")
    } else {
        patent
            .title
            .split_whitespace()
            .take(5)
            .collect::<Vec<_>>()
            .join(" ")
    };
    if query.trim().is_empty() {
        return Json(json!({ "similar": similar, "source": "local" }));
    }

    let norm_self = normalize_patent_no_for_dedup(&patent.patent_number);
    let mut seen_keys: std::collections::HashSet<String> = similar
        .iter()
        .filter_map(|p| {
            let pn = normalize_patent_no_for_dedup(p["patent_number"].as_str().unwrap_or(""));
            if !pn.is_empty() {
                Some(pn)
            } else {
                p["id"].as_str().map(|s| s.to_string())
            }
        })
        .collect();

    let req = SearchRequest {
        query,
        page: 1,
        page_size: 10,
        country: None,
        date_from: None,
        date_to: None,
        search_type: None,
        sort_by: None,
        ipc: None,
        cpc: None,
        region: None,
        // MA3：推荐位不做显式语言过滤，None = 走 region/自动判定旧路径
        language: None,
        // MA4b：推荐位按标题关键词找相似，不带申请人过滤（None/false = 旧行为逐字不变）
        assignee: None,
        exact_assignee: false,
    };

    let online_res = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        super::api_search_online(State(s), Json(req)),
    )
    .await;

    let mut source = "local";
    if let Ok(Json(result)) = online_res {
        if let Some(patents) = result.get("patents").and_then(|p| p.as_array()) {
            let before = similar.len();
            for p in patents {
                if similar.len() >= 5 {
                    break;
                }
                let pid = p.get("id").and_then(|i| i.as_str()).unwrap_or("");
                if pid == id || pid == patent.id {
                    continue;
                }
                let pn = normalize_patent_no_for_dedup(
                    p.get("patent_number")
                        .and_then(|v| v.as_str())
                        .unwrap_or(""),
                );
                if !norm_self.is_empty() && pn == norm_self {
                    continue;
                }
                let key = if pn.is_empty() { pid.to_string() } else { pn };
                if !key.is_empty() && !seen_keys.insert(key) {
                    continue;
                }
                similar.push(p.clone());
            }
            if similar.len() > before {
                source = if before > 0 { "hybrid" } else { "online" };
            }
        }
    }

    Json(json!({ "similar": similar, "source": source }))
}

async fn fetch_patent(num: &str, source: &str) -> anyhow::Result<Patent> {
    let client = crate::common::build_upstream_client();
    match source {
        "uspto" => fetch_uspto(&client, num).await,
        _ => fetch_epo(&client, num).await,
    }
}

async fn fetch_epo(client: &reqwest::Client, num: &str) -> anyhow::Result<Patent> {
    let encoded = urlencoding::encode(num);
    let url = format!(
        "https://ops.epo.org/3.2/rest-services/published-data/publication/epodoc/{encoded}/biblio"
    );
    let raw = client
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .await?
        .text()
        .await?;
    let json: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();
    Ok(Patent {
        id: uuid::Uuid::new_v4().to_string(),
        patent_number: num.to_string(),
        title: efld(&json, "invention-title"),
        abstract_text: efld(&json, "abstract"),
        description: String::new(),
        claims: String::new(),
        applicant: efld(&json, "applicant"),
        inventor: efld(&json, "inventor"),
        filing_date: efld(&json, "date-of-filing"),
        publication_date: efld(&json, "date-of-publication"),
        grant_date: None,
        ipc_codes: efld(&json, "classification-ipc"),
        cpc_codes: String::new(),
        priority_date: String::new(),
        country: num.chars().take(2).collect(),
        kind_code: String::new(),
        family_id: None,
        legal_status: String::new(),
        citations: "[]".into(),
        cited_by: "[]".into(),
        source: "epo".into(),
        raw_json: raw,
        created_at: chrono::Utc::now().to_rfc3339(),
        images: "[]".into(),
        pdf_url: String::new(),
    })
}

async fn fetch_uspto(client: &reqwest::Client, num: &str) -> anyhow::Result<Patent> {
    let clean = num.replace("US", "").replace('-', "");
    let url = format!("https://api.patentsview.org/patents/query?q={{\"patent_number\":\"{clean}\"}}&f=[\"patent_number\",\"patent_title\",\"patent_abstract\",\"patent_date\",\"assignee_organization\"]");
    let raw = client.get(&url).send().await?.text().await?;
    let json: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();
    let p = json["patents"].as_array().and_then(|a| a.first());
    Ok(Patent {
        id: uuid::Uuid::new_v4().to_string(),
        patent_number: num.to_string(),
        title: p
            .and_then(|v| v["patent_title"].as_str())
            .unwrap_or("")
            .into(),
        abstract_text: p
            .and_then(|v| v["patent_abstract"].as_str())
            .unwrap_or("")
            .into(),
        description: String::new(),
        claims: String::new(),
        applicant: p
            .and_then(|v| v["assignee_organization"].as_str())
            .unwrap_or("")
            .into(),
        inventor: String::new(),
        filing_date: p
            .and_then(|v| v["patent_date"].as_str())
            .unwrap_or("")
            .into(),
        publication_date: String::new(),
        grant_date: None,
        ipc_codes: String::new(),
        cpc_codes: String::new(),
        priority_date: String::new(),
        country: "US".into(),
        kind_code: String::new(),
        family_id: None,
        legal_status: String::new(),
        citations: "[]".into(),
        cited_by: "[]".into(),
        source: "uspto".into(),
        raw_json: raw,
        created_at: chrono::Utc::now().to_rfc3339(),
        images: "[]".into(),
        pdf_url: String::new(),
    })
}

/// Generate a printable HTML page for PDF export (browser Print → Save as PDF)
pub async fn api_patent_pdf(
    Path(id): Path<String>,
    State(s): State<AppState>,
) -> impl IntoResponse {
    let db_get = s.db.clone();
    let id_get = id.clone();
    let mut patent = match tokio::task::spawn_blocking(move || db_get.get_patent(&id_get)).await {
        Ok(Ok(Some(p))) => p,
        _ => {
            return (
                StatusCode::NOT_FOUND,
                [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
                "<h1>Patent not found</h1>".to_string(),
            );
        }
    };

    // Auto-enrich if missing full text — try Google Patents free first, then SerpAPI
    if patent.description.len() < 50 || patent.claims.len() < 50 {
        println!(
            "[PDF] Auto-enriching patent {} before PDF generation",
            patent.patent_number
        );

        // MB2: 调用统一富化核心（合并第三份复制实现）
        let _ = crate::search::enrichment::enrich_patent_free(&s.db, &id).await;
        // 重新读取富化后的专利
        let db_reget = s.db.clone();
        let id_reget = id.clone();
        if let Ok(Ok(Some(p))) =
            tokio::task::spawn_blocking(move || db_reget.get_patent(&id_reget)).await
        {
            patent = p;
        }

        // Try SerpAPI for richer data if free scrape didn't get enough
        let api_key = s
            .config
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .next_serpapi_key();
        if let Some(ref api_key) = api_key {
            let lang = if patent.country == "CN" || patent.patent_number.starts_with("CN") {
                "zh"
            } else {
                "en"
            };
            let patent_id_param = format!("patent/{}/{}", patent.patent_number, lang);
            let url = format!(
                "https://serpapi.com/search.json?engine=google_patents_details&patent_id={}&api_key={}",
                urlencoding::encode(&patent_id_param), api_key
            );
            if let Ok(client) = reqwest::Client::builder()
                .connect_timeout(std::time::Duration::from_secs(5))
                .timeout(std::time::Duration::from_secs(20))
                .build()
            {
                if let Ok(resp) = client.get(&url).send().await {
                    if let Ok(body) = resp.text().await {
                        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
                            if json.get("error").is_none() {
                                let desc = json["description"].as_str().unwrap_or("");
                                if !desc.is_empty() {
                                    patent.description = desc.to_string();
                                }
                                let abs = json["abstract"].as_str().unwrap_or("");
                                if !abs.is_empty() && patent.abstract_text.is_empty() {
                                    patent.abstract_text = abs.to_string();
                                }
                                if let Some(claims_arr) = json["claims"].as_array() {
                                    let claims = claims_arr
                                        .iter()
                                        .filter_map(|v| v.as_str())
                                        .collect::<Vec<_>>()
                                        .join("\n\n");
                                    if !claims.is_empty() {
                                        patent.claims = claims;
                                    }
                                }
                                if let Some(images) = json["images"].as_array() {
                                    let img_urls: Vec<&str> =
                                        images.iter().filter_map(|v| v.as_str()).collect();
                                    if !img_urls.is_empty() {
                                        patent.images =
                                            serde_json::to_string(&img_urls).unwrap_or_default();
                                    }
                                }
                                if let Some(pdf) = json["pdf"].as_str() {
                                    patent.pdf_url = pdf.to_string();
                                }
                                // Save enriched data
                                let db_save = s.db.clone();
                                let patent_save = patent.clone();
                                let _ = tokio::task::spawn_blocking(move || {
                                    if let Ok(id) = db_save.insert_patent(&patent_save) {
                                        crate::db::vector::try_compute_and_save_embedding(
                                            &db_save,
                                            &id,
                                            &format!(
                                                "{} {}",
                                                patent_save.title, patent_save.abstract_text
                                            ),
                                        );
                                    }
                                })
                                .await;
                                println!(
                                    "[PDF] Enriched: desc={} claims={}",
                                    patent.description.len(),
                                    patent.claims.len()
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    let esc = |s: &str| -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#x27;")
    };

    let safe_pdf_url = {
        let trimmed = patent.pdf_url.trim();
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            Some(esc(trimmed))
        } else {
            None
        }
    };

    let desc_html = if patent.description.is_empty() {
        "<p style='color:#999;'>说明书内容未加载。请先在详情页点击「加载全文」后再导出。</p>"
            .to_string()
    } else {
        format!(
            "<pre style='white-space:pre-wrap;font-family:SimSun,serif;line-height:1.8;'>{}</pre>",
            esc(&patent.description)
        )
    };

    // Build images HTML
    let images_html = {
        let imgs: Vec<String> = serde_json::from_str(&patent.images).unwrap_or_default();
        if imgs.is_empty() {
            // No image URLs available — embed PDF directly via iframe (browser renders first page)
            if let Some(ref pdf) = safe_pdf_url {
                format!(
                    "<h2>附图</h2>\n\
                     <div style='text-align:center;margin:20px 0;'>\
                     <embed src='{pdf}' type='application/pdf' width='100%' height='700px'>\
                     <p style='color:#666;font-size:12px;margin-top:8px;'>\
                     <a href='{pdf}' target='_blank' rel='noopener noreferrer'>📥 下载完整 PDF 文件</a></p>\
                     </div>"
                )
            } else {
                String::new()
            }
        } else {
            let mut html = String::from("<h2>附图</h2>\n");
            for (i, url) in imgs.iter().enumerate() {
                if !crate::routes::cnipa_companion::is_safe_image_url(url) {
                    continue;
                }
                let img_src = if url.trim().starts_with("data:image/") {
                    esc(url.trim())
                } else {
                    format!("/api/patent/image-proxy?url={}", urlencoding::encode(url))
                };
                html.push_str(&format!(
                    "<div style='text-align:center;margin:20px 0;page-break-inside:avoid;'>\
                     <img src='{}' alt='图 {}' style='max-width:100%;max-height:700px;'>\
                     <p style='color:#666;font-size:12px;'>图 {}</p></div>\n",
                    img_src,
                    i + 1,
                    i + 1
                ));
            }
            // Also add PDF download link if available
            if let Some(ref pdf) = safe_pdf_url {
                html.push_str(&format!(
                    "<div style='text-align:center;margin:20px 0;'>\
                     <p style='color:#666;font-size:12px;'>\
                     <a href='{pdf}' target='_blank' rel='noopener noreferrer'>📥 下载完整 PDF 文件</a></p>\
                     </div>"
                ));
            }
            html
        }
    };

    let claims_html = if patent.claims.is_empty() {
        "<p style='color:#999;'>权利要求内容未加载。</p>".to_string()
    } else {
        format!(
            "<pre style='white-space:pre-wrap;font-family:SimSun,serif;line-height:1.8;'>{}</pre>",
            esc(&patent.claims)
        )
    };

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<title>{number} - {title}</title>
<style>
@media print {{
    body {{ margin: 15mm; }}
    .no-print {{ display: none !important; }}
    h1 {{ font-size: 18pt; }}
    h2 {{ font-size: 14pt; page-break-before: always; }}
    h2:first-of-type {{ page-break-before: avoid; }}
}}
body {{ font-family: SimSun, 'Times New Roman', serif; max-width: 800px; margin: 0 auto; padding: 20px; color: #222; line-height: 1.6; }}
h1 {{ text-align: center; border-bottom: 2px solid #333; padding-bottom: 10px; }}
.meta-table {{ width: 100%; border-collapse: collapse; margin: 20px 0; }}
.meta-table td {{ border: 1px solid #ccc; padding: 6px 12px; }}
.meta-table td:first-child {{ background: #f5f5f5; font-weight: bold; width: 120px; }}
h2 {{ color: #1a5276; border-bottom: 1px solid #ccc; padding-bottom: 5px; margin-top: 30px; }}
.btn-print {{ display: inline-block; padding: 10px 30px; background: #238636; color: white; border: none; border-radius: 6px; font-size: 16px; cursor: pointer; margin: 20px auto; }}
.btn-print:hover {{ background: #2ea043; }}
.top-actions {{ text-align: center; margin-bottom: 20px; }}
</style>
</head>
<body>
<div class="no-print top-actions">
    <button class="btn-print" onclick="window.print()">🖨️ 打印 / 保存为 PDF</button>
    <button class="btn-print" style="background:#555;" onclick="window.close()">关闭</button>
</div>
<h1>{title}</h1>
<p style="text-align:center;color:#666;font-size:14px;">专利号: {number}</p>
<table class="meta-table">
<tr><td>申请人</td><td>{applicant}</td></tr>
<tr><td>发明人</td><td>{inventor}</td></tr>
<tr><td>申请日</td><td>{filing_date}</td></tr>
<tr><td>公开日</td><td>{pub_date}</td></tr>
<tr><td>国家/地区</td><td>{country}</td></tr>
<tr><td>IPC 分类</td><td>{ipc}</td></tr>
<tr><td>法律状态</td><td>{legal}</td></tr>
</table>

<h2>摘要</h2>
<p>{abstract_text}</p>

<h2>权利要求书</h2>
{claims_html}

<h2>说明书</h2>
{desc_html}

{images_html}

<div class="no-print top-actions" style="margin-top:40px;">
    <button class="btn-print" onclick="window.print()">🖨️ 打印 / 保存为 PDF</button>
</div>
</body>
</html>"#,
        title = esc(&patent.title),
        number = esc(&patent.patent_number),
        applicant = esc(&patent.applicant),
        inventor = esc(&patent.inventor),
        filing_date = esc(&patent.filing_date),
        pub_date = esc(&patent.publication_date),
        country = esc(&patent.country),
        ipc = esc(&patent.ipc_codes),
        legal = esc(&dedup_legal_status_summary(&patent.legal_status)),
        abstract_text = esc(&patent.abstract_text),
        claims_html = claims_html,
        desc_html = desc_html,
        images_html = images_html,
    );

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        html,
    )
}

const ALLOWED_PATENT_IMAGE_HOSTS: &[&str] = &[
    "patentimages.storage.googleapis.com",
    "worldwide.espacenet.com",
    "image.patent.k.sogou.com",
];
const MAX_PATENT_IMAGE_BYTES: usize = 20 * 1024 * 1024;

fn allowed_patent_image_mime(content_type: Option<&str>) -> Option<&'static str> {
    let mime = content_type?.split(';').next()?.trim();

    if mime.eq_ignore_ascii_case("image/png") {
        Some("image/png")
    } else if mime.eq_ignore_ascii_case("image/jpeg") {
        Some("image/jpeg")
    } else if mime.eq_ignore_ascii_case("image/gif") {
        Some("image/gif")
    } else if mime.eq_ignore_ascii_case("image/webp") {
        Some("image/webp")
    } else if mime.eq_ignore_ascii_case("image/bmp") {
        Some("image/bmp")
    } else if mime.eq_ignore_ascii_case("image/avif") {
        Some("image/avif")
    } else if mime.eq_ignore_ascii_case("image/tiff") {
        Some("image/tiff")
    } else if mime.eq_ignore_ascii_case("application/pdf") {
        Some("application/pdf")
    } else {
        None
    }
}

fn image_content_length_is_within_limit(content_length: Option<u64>) -> bool {
    content_length
        .map(|length| length <= MAX_PATENT_IMAGE_BYTES as u64)
        .unwrap_or(true)
}

fn image_body_can_accept_chunk(current_len: usize, chunk_len: usize) -> bool {
    match current_len.checked_add(chunk_len) {
        Some(total_len) => total_len <= MAX_PATENT_IMAGE_BYTES,
        None => false,
    }
}

/// Validate an upstream patent-image URL before proxying it.
///
/// The parsed URL is returned so callers preserve its path and query while avoiding
/// string-prefix parsing mistakes such as user-info or subdomain host spoofing.
fn validate_patent_image_url(raw_url: &str) -> Result<reqwest::Url, &'static str> {
    let url = reqwest::Url::parse(raw_url).map_err(|_| "Invalid image URL")?;

    if url.scheme() != "https" {
        return Err("Only HTTPS patent image URLs are allowed");
    }

    let Some(host) = url.host_str() else {
        return Err("Only patent image URLs from allowed domains are allowed");
    };
    if !ALLOWED_PATENT_IMAGE_HOSTS.contains(&host) {
        return Err("Only patent image URLs from allowed domains are allowed");
    }

    if url.port_or_known_default() != Some(443) {
        return Err("Only default HTTPS ports are allowed");
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Image URLs must not include user credentials");
    }

    Ok(url)
}

/// Proxy for patent images (bypass GFW blocking of patentimages.storage.googleapis.com)
pub async fn api_patent_image_proxy(
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> impl IntoResponse {
    let url = match params.get("url") {
        Some(raw_url) => match validate_patent_image_url(raw_url) {
            Ok(url) => url,
            Err(message) => {
                return (
                    StatusCode::FORBIDDEN,
                    [(header::CONTENT_TYPE, "text/plain")],
                    message.as_bytes().to_vec(),
                );
            }
        },
        None => {
            return (
                StatusCode::BAD_REQUEST,
                [(header::CONTENT_TYPE, "text/plain")],
                vec![],
            );
        }
    };

    // 尊重系统/环境变量代理：patentimages.storage.googleapis.com 在国内需经代理访问；
    // SSRF 边界已由 validate_patent_image_url 白名单 + HTTPS + 禁止重定向守住。
    // 使用进程级复用连接池 + 短退避重试，避免 20+ 附图并发加载时反复冷握手触发 502。
    static IMAGE_PROXY_CLIENT: std::sync::OnceLock<Result<reqwest::Client, String>> =
        std::sync::OnceLock::new();
    let client = match IMAGE_PROXY_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(30))
            .pool_max_idle_per_host(8)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| e.to_string())
    }) {
        Ok(client) => client,
        Err(_) => {
            return (
                StatusCode::BAD_GATEWAY,
                [(header::CONTENT_TYPE, "text/plain")],
                b"Image proxy is temporarily unavailable".to_vec(),
            );
        }
    };

    let mut last_resp: Option<Result<reqwest::Response, reqwest::Error>> = None;
    for attempt in 0..3u8 {
        if attempt > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(350 * u64::from(attempt))).await;
        }
        let res = client
            .get(url.clone())
            .header("User-Agent", "Mozilla/5.0")
            .send()
            .await;
        let should_retry = match &res {
            Ok(r) => r.status().as_u16() == 429 || r.status().is_server_error(),
            Err(_) => true,
        };
        last_resp = Some(res);
        if !should_retry {
            break;
        }
    }

    let Some(resp_result) = last_resp else {
        return (
            StatusCode::BAD_GATEWAY,
            [(header::CONTENT_TYPE, "text/plain")],
            b"Failed to fetch image".to_vec(),
        );
    };

    match resp_result {
        Ok(mut resp) => {
            if !resp.status().is_success() {
                return (
                    StatusCode::BAD_GATEWAY,
                    [(header::CONTENT_TYPE, "text/plain")],
                    format!("Upstream: {}", resp.status()).into_bytes(),
                );
            }
            let content_type = match allowed_patent_image_mime(
                resp.headers()
                    .get(header::CONTENT_TYPE)
                    .and_then(|value| value.to_str().ok()),
            ) {
                Some(content_type) => content_type,
                None => {
                    return (
                        StatusCode::BAD_GATEWAY,
                        [(header::CONTENT_TYPE, "text/plain")],
                        b"Upstream returned an unsupported image type".to_vec(),
                    );
                }
            };
            if !image_content_length_is_within_limit(resp.content_length()) {
                return (
                    StatusCode::BAD_GATEWAY,
                    [(header::CONTENT_TYPE, "text/plain")],
                    b"Image exceeds the 20 MiB limit".to_vec(),
                );
            }

            let mut image = Vec::with_capacity(
                resp.content_length()
                    .unwrap_or_default()
                    .min(MAX_PATENT_IMAGE_BYTES as u64) as usize,
            );
            loop {
                match resp.chunk().await {
                    Ok(Some(chunk)) => {
                        if !image_body_can_accept_chunk(image.len(), chunk.len()) {
                            return (
                                StatusCode::BAD_GATEWAY,
                                [(header::CONTENT_TYPE, "text/plain")],
                                b"Image exceeds the 20 MiB limit".to_vec(),
                            );
                        }
                        image.extend_from_slice(&chunk);
                    }
                    Ok(None) => break,
                    Err(_) => {
                        return (
                            StatusCode::BAD_GATEWAY,
                            [(header::CONTENT_TYPE, "text/plain")],
                            b"Failed to read image".to_vec(),
                        );
                    }
                }
            }

            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, content_type)],
                image,
            )
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            [(header::CONTENT_TYPE, "text/plain")],
            b"Failed to fetch image".to_vec(),
        ),
    }
}

// ── 法律状态查询（三级降级链）/ Legal Status Query (3-level degradation chain) ──

/// GET /api/patent/:id/legal-status — 查询专利法律状态
pub async fn api_patent_legal_status(
    State(s): State<AppState>,
    Path(patent_number): Path<String>,
) -> Json<serde_json::Value> {
    let config = s.config.clone();
    let epo_creds = config
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .epo_credentials();
    let epo_info = if let Some((k, sec)) = epo_creds {
        Some(
            crate::search::providers::epo_ops::fetch_epo_legal_and_citations(
                &patent_number,
                &k,
                &sec,
            )
            .await,
        )
    } else {
        None
    };

    if let Some(ref info) = epo_info {
        let citations_json = serde_json::to_string(&info.cited_patents).ok();
        let cited_by_json = serde_json::to_string(&info.citing_patents).ok();
        let status_to_save =
            if info.legal_status != crate::search::providers::epo_ops::LegalStatus::Unknown {
                info.legal_status_text.as_str()
            } else {
                ""
            };
        let db_legal = s.db.clone();
        let pn_legal = patent_number.clone();
        let status_owned = status_to_save.to_string();
        let family_owned = info.family_id.clone();
        let _ = tokio::task::spawn_blocking(move || {
            let _ = db_legal.update_patent_legal_and_citations(
                &pn_legal,
                &status_owned,
                family_owned.as_deref(),
                citations_json.as_deref(),
                cited_by_json.as_deref(),
            );
        })
        .await;
    }

    match fetch_legal_status(&patent_number, &config).await {
        Ok(mut result) => {
            if result.events.is_empty() {
                if let Some(info) = epo_info {
                    if info.legal_status != crate::search::providers::epo_ops::LegalStatus::Unknown
                    {
                        result.current_status = info.legal_status_text;
                        result.source = info.source;
                    }
                }
            }
            // 更新本地 Patent 记录的 legal_status 字段（保留标准状态标签以联动 FTO 判定）
            if !result.current_status.is_empty() && result.current_status != "未知" {
                let status_text = if result.events.is_empty() {
                    result.current_status.clone()
                } else {
                    let (_, _, mapped_summary) =
                        map_google_patents_events_to_status(&result.events);
                    if !mapped_summary.is_empty() {
                        mapped_summary
                    } else {
                        let events_summary = result
                            .events
                            .iter()
                            .take(5)
                            .map(|e| format!("{} ({})", e.title, e.date))
                            .collect::<Vec<_>>()
                            .join("; ");
                        format!("{} — {}", result.current_status, events_summary)
                    }
                };
                let db_st = s.db.clone();
                let pn_st = patent_number.clone();
                let _ = tokio::task::spawn_blocking(move || {
                    let _ = db_st.update_patent_legal_status(&pn_st, &status_text);
                })
                .await;
            }
            Json(json!({"status": "ok", "result": result}))
        }
        Err(e) => Json(json!({"status": "error", "message": e.to_string()})),
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateLegalStatusRequest {
    pub legal_status: String,
}

/// POST /api/patent/:id/legal-status — 手动标注或更新专利法律状态（Batch 11 / v0.9.54）
pub async fn api_update_patent_legal_status(
    State(s): State<AppState>,
    Path(patent_id): Path<String>,
    Json(req): Json<UpdateLegalStatusRequest>,
) -> Json<serde_json::Value> {
    let status_trimmed = req.legal_status.trim().to_string();
    if status_trimmed.is_empty() {
        return Json(json!({"status": "error", "message": "legal_status is required"}));
    }
    let normalized =
        crate::search::providers::epo_ops::LegalStatus::from_str_lossy(&status_trimmed);
    let db_upd = s.db.clone();
    let pid_upd = patent_id.clone();
    let st_upd = status_trimmed.clone();
    match tokio::task::spawn_blocking(move || db_upd.update_patent_legal_status(&pid_upd, &st_upd))
        .await
    {
        Ok(Ok(_)) => {}
        Ok(Err(e)) => return Json(json!({"status": "error", "message": e.to_string()})),
        Err(e) => {
            return Json(json!({"status": "error", "message": format!("task join error: {e}")}));
        }
    }
    Json(json!({
        "status": "ok",
        "patent_id": patent_id,
        "legal_status": status_trimmed,
        "normalized_status": normalized.as_str(),
        "badge_color": normalized.badge_color(),
    }))
}

fn parse_patent_number_list(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "[]" {
        return Vec::new();
    }
    if let Ok(arr) = serde_json::from_str::<Vec<String>>(trimmed) {
        return arr
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    trimmed
        .split([',', ';', '\n'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// GET /api/patent/:id/citation-graph — 返回专利前后向引文与同族节点/边 JSON（Batch 11 / v0.9.54）
pub async fn api_patent_citation_graph(
    State(s): State<AppState>,
    Path(patent_id): Path<String>,
) -> Json<serde_json::Value> {
    let db_cg = s.db.clone();
    let cg_res = tokio::task::spawn_blocking(move || {
        let patent = db_cg.get_patent(&patent_id)?;
        let Some(p) = patent else {
            return Ok(None);
        };
        let family = p
            .family_id
            .as_deref()
            .and_then(|fid| db_cg.list_family_patents(fid, &p.patent_number).ok())
            .unwrap_or_default();
        Ok::<_, anyhow::Error>(Some((p, family)))
    })
    .await;
    let (patent, family_rows) = match cg_res {
        Ok(Ok(Some(pair))) => pair,
        Ok(Ok(None)) => return Json(json!({"status": "error", "message": "Patent not found"})),
        Ok(Err(e)) => return Json(json!({"status": "error", "message": e.to_string()})),
        Err(e) => {
            return Json(json!({"status": "error", "message": format!("task join error: {e}")}));
        }
    };

    let normalized =
        crate::search::providers::epo_ops::LegalStatus::from_str_lossy(&patent.legal_status);
    let cited_patents = parse_patent_number_list(&patent.citations);
    let citing_patents = parse_patent_number_list(&patent.cited_by);
    let family_patents: Vec<serde_json::Value> = family_rows
        .into_iter()
        .map(|fp| {
            let fn_norm =
                crate::search::providers::epo_ops::LegalStatus::from_str_lossy(&fp.legal_status);
            json!({
                "patent_number": fp.patent_number,
                "title": fp.title,
                "country": fp.country,
                "legal_status": fp.legal_status,
                "normalized_status": fn_norm.as_str(),
                "badge_color": fn_norm.badge_color(),
            })
        })
        .collect();

    let mut nodes = vec![json!({
        "id": patent.patent_number,
        "label": patent.patent_number,
        "title": patent.title,
        "role": "center",
        "legal_status": patent.legal_status,
        "normalized_status": normalized.as_str(),
        "badge_color": normalized.badge_color(),
    })];
    let mut edges = Vec::new();

    for cited in &cited_patents {
        nodes.push(json!({
            "id": cited,
            "label": cited,
            "role": "cited",
        }));
        edges.push(json!({
            "from": patent.patent_number,
            "to": cited,
            "relation": "cites",
        }));
    }
    for citing in &citing_patents {
        nodes.push(json!({
            "id": citing,
            "label": citing,
            "role": "citing",
        }));
        edges.push(json!({
            "from": citing,
            "to": patent.patent_number,
            "relation": "cited_by",
        }));
    }
    for fp in &family_patents {
        if let Some(pn) = fp.get("patent_number").and_then(|v| v.as_str()) {
            nodes.push(json!({
                "id": pn,
                "label": pn,
                "title": fp.get("title").and_then(|v| v.as_str()).unwrap_or(""),
                "role": "family",
                "badge_color": fp.get("badge_color").and_then(|v| v.as_str()).unwrap_or("gray"),
            }));
            edges.push(json!({
                "from": patent.patent_number,
                "to": pn,
                "relation": "same_family",
            }));
        }
    }

    Json(json!({
        "status": "ok",
        "patent_number": patent.patent_number,
        "title": patent.title,
        "legal_status": patent.legal_status,
        "normalized_status": normalized.as_str(),
        "badge_color": normalized.badge_color(),
        "family_id": patent.family_id,
        "cited_patents": cited_patents,
        "citing_patents": citing_patents,
        "family_patents": family_patents,
        "nodes": nodes,
        "edges": edges,
    }))
}

/// 三级法律状态查询链 / 3-level legal status query chain
async fn fetch_legal_status(
    patent_number: &str,
    config: &Arc<RwLock<super::AppConfig>>,
) -> anyhow::Result<LegalStatusResult> {
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();

    // 第 1 级：Google Patents（已有 SerpAPI）
    if let Ok(result) = fetch_legal_from_google_patents(patent_number, config).await {
        if !result.events.is_empty() {
            return Ok(result);
        }
    }

    // 第 2 级：搜狗搜索国知局公告（Lens.org 已屏蔽）
    if let Ok(result) = fetch_legal_from_sogou(patent_number).await {
        if !result.events.is_empty() {
            return Ok(result);
        }
    }

    // 全部失败，返回未知状态
    Ok(LegalStatusResult {
        patent_number: patent_number.to_string(),
        current_status: "未知".to_string(),
        events: vec![],
        source: "none".to_string(),
        updated_at: now,
    })
}

/// 第 1 级：Google Patents Details（通过 SerpAPI）
async fn fetch_legal_from_google_patents(
    patent_number: &str,
    config: &Arc<RwLock<super::AppConfig>>,
) -> anyhow::Result<LegalStatusResult> {
    let serpapi_key = config
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .next_serpapi_key();
    let Some(ref serpapi_key) = serpapi_key else {
        return Err(anyhow::anyhow!("SerpAPI key not configured"));
    };

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(15))
        .build()?;

    let patent_id_param = if patent_number.starts_with("patent/") {
        patent_number.to_string()
    } else {
        let lang = if patent_number.to_ascii_uppercase().starts_with("CN") {
            "zh"
        } else {
            "en"
        };
        format!("patent/{}/{}", patent_number, lang)
    };
    let url = format!(
        "https://serpapi.com/search.json?engine=google_patents_details&patent_id={}&api_key={}",
        urlencoding::encode(&patent_id_param),
        serpapi_key
    );

    let resp = client.get(&url).send().await?;
    if !resp.status().is_success() {
        return Err(anyhow::anyhow!("SerpAPI returned {}", resp.status()));
    }

    let json: serde_json::Value = resp.json().await?;
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let mut events = parse_google_patents_legal_events(&json);

    let mut current_status = infer_current_status(&events);
    if current_status == "未知" {
        if let Some(raw_status) = json["legal_status"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let normalized =
                crate::search::providers::epo_ops::LegalStatus::from_str_lossy(raw_status);
            current_status = legal_status_cn_label(normalized, raw_status).to_string();
            if events.is_empty() && current_status != "未知" {
                events.push(LegalEvent {
                    date: now.clone(),
                    title: raw_status.to_string(),
                    description: String::new(),
                });
            }
        }
    }

    Ok(LegalStatusResult {
        patent_number: patent_number.to_string(),
        current_status,
        events,
        source: "google_patents".to_string(),
        updated_at: now,
    })
}

/// 第 2 级：搜狗搜索国知局公告页面（Lens.org 已屏蔽）
async fn fetch_legal_from_sogou(patent_number: &str) -> anyhow::Result<LegalStatusResult> {
    // 搜狗必须直连（不走代理），否则触发反爬虫
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(15))
        .no_proxy()
        .build()?;

    let query = format!("{} 法律状态 专利", patent_number);
    let url = format!(
        "https://www.sogou.com/web?query={}&num=10",
        urlencoding::encode(&query)
    );

    let resp = client
        .get(&url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
        )
        .header("Accept-Language", "zh-CN,zh;q=0.9")
        .header("Accept", "text/html,application/xhtml+xml")
        .send()
        .await?;

    let html = resp.text().await?;
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let mut events = Vec::new();

    // 从搜索结果摘要中提取法律状态关键词
    let status_keywords = [
        "授权",
        "有效",
        "无效",
        "驳回",
        "撤回",
        "实审",
        "公开",
        "审查中",
        "失效",
        "届满",
        "缴费",
        "转让",
        "许可",
        "Grant",
        "Active",
        "Expired",
        "Rejected",
        "Withdrawn",
    ];

    // 从整个页面中提取法律状态关键词（搜索词已限定专利号，结果都是相关的）
    // 先移除 script/style 标签及其内容，避免 JS/CSS 噪声（预编译 regex 避免重复开销）
    use std::sync::OnceLock;
    static RE_SCRIPT: OnceLock<Result<regex::Regex, regex::Error>> = OnceLock::new();
    static RE_STYLE: OnceLock<Result<regex::Regex, regex::Error>> = OnceLock::new();
    static RE_TAG: OnceLock<Result<regex::Regex, regex::Error>> = OnceLock::new();
    let re_script = match RE_SCRIPT
        .get_or_init(|| regex::Regex::new(r"(?is)<script[^>]*>.*?</script>"))
        .as_ref()
    {
        Ok(regex) => regex,
        Err(error) => {
            tracing::error!(error = %error, "Failed to initialize Sogou script regex");
            return Err(anyhow::anyhow!("无法初始化法律状态页面解析器"));
        }
    };
    let re_style = match RE_STYLE
        .get_or_init(|| regex::Regex::new(r"(?is)<style[^>]*>.*?</style>"))
        .as_ref()
    {
        Ok(regex) => regex,
        Err(error) => {
            tracing::error!(error = %error, "Failed to initialize Sogou style regex");
            return Err(anyhow::anyhow!("无法初始化法律状态页面解析器"));
        }
    };
    let re_tag = match RE_TAG
        .get_or_init(|| regex::Regex::new(r"<[^>]*>"))
        .as_ref()
    {
        Ok(regex) => regex,
        Err(error) => {
            tracing::error!(error = %error, "Failed to initialize Sogou HTML tag regex");
            return Err(anyhow::anyhow!("无法初始化法律状态页面解析器"));
        }
    };
    let no_script = re_script.replace_all(&html, " ");
    let no_style = re_style.replace_all(&no_script, " ");
    // Strip HTML tags for clean text matching
    let clean_html = re_tag.replace_all(&no_style, " ").to_string();

    for kw in &status_keywords {
        if clean_html.contains(kw) {
            if let Some(pos) = clean_html.find(kw) {
                // 用 char_indices 安全提取上下文，避免 UTF-8 边界 panic
                let chars: Vec<(usize, char)> = clean_html.char_indices().collect();
                let char_pos = chars.iter().position(|(i, _)| *i == pos).unwrap_or(0);
                let ctx_start_idx = char_pos.saturating_sub(30);
                let ctx_end_idx = (char_pos + 30).min(chars.len() - 1);
                let byte_start = chars[ctx_start_idx].0;
                let byte_end = if ctx_end_idx + 1 < chars.len() {
                    chars[ctx_end_idx + 1].0
                } else {
                    clean_html.len()
                };
                let context = clean_html[byte_start..byte_end].trim().to_string();

                // 过滤非有效中文描述：非中文字符占比 > 70% 则跳过
                let chinese_count = context
                    .chars()
                    .filter(|c| *c >= '\u{4e00}' && *c <= '\u{9fff}')
                    .count();
                let total_non_space = context.chars().filter(|c| !c.is_whitespace()).count();
                if total_non_space > 0 && (chinese_count as f64 / total_non_space as f64) < 0.3 {
                    continue;
                }

                events.push(LegalEvent {
                    date: now.clone(),
                    title: kw.to_string(),
                    description: context,
                });
            }
        }
    }

    // 去重
    let mut seen = std::collections::HashSet::new();
    events.retain(|e| seen.insert(e.title.clone()));

    let current_status = infer_current_status(&events);

    Ok(LegalStatusResult {
        patent_number: patent_number.to_string(),
        current_status,
        events,
        source: "sogou".to_string(),
        updated_at: now,
    })
}

/// 解析 Google Patents / SerpAPI `legal_events` 数组
pub(crate) fn parse_google_patents_legal_events(json: &serde_json::Value) -> Vec<LegalEvent> {
    let mut events = Vec::new();
    if let Some(legal_events) = json["legal_events"].as_array() {
        for e in legal_events {
            let title = e["title"]
                .as_str()
                .or_else(|| e["code"].as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let date = e["date"].as_str().unwrap_or("").trim().to_string();
            let desc = e["description"].as_str().unwrap_or("").trim().to_string();
            if !title.is_empty() || !desc.is_empty() {
                let effective_title = if title.is_empty() {
                    desc.clone()
                } else {
                    title
                };
                events.push(LegalEvent {
                    date,
                    title: effective_title,
                    description: desc,
                });
            }
        }
    }
    events
}

fn legal_status_cn_label(
    status: crate::search::providers::epo_ops::LegalStatus,
    raw_text: &str,
) -> &'static str {
    use crate::search::providers::epo_ops::LegalStatus;
    let lower = raw_text.to_ascii_lowercase();
    match status {
        LegalStatus::Expired => "已失效",
        LegalStatus::Rejected => {
            if lower.contains("withdrawn")
                || lower.contains("abandoned")
                || raw_text.contains("撤回")
                || raw_text.contains("视撤")
                || raw_text.contains("放弃")
            {
                "撤回"
            } else if lower.contains("rejected") || raw_text.contains("驳回") {
                "驳回"
            } else {
                "无效"
            }
        }
        LegalStatus::Active => "有效",
        LegalStatus::Pending => {
            if raw_text.contains("公开") && !raw_text.contains("审") {
                "公开"
            } else {
                "审查中"
            }
        }
        LegalStatus::Unknown => "未知",
    }
}

/// 将法律事件列表按时间倒序映射为标准 `LegalStatus`、中文状态标签及入库摘要（供 FTO 联动消费）
pub(crate) fn map_google_patents_events_to_status(
    events: &[LegalEvent],
) -> (
    crate::search::providers::epo_ops::LegalStatus,
    &'static str,
    String,
) {
    use crate::search::providers::epo_ops::LegalStatus;
    if events.is_empty() {
        return (LegalStatus::Unknown, "未知", String::new());
    }

    // 按日期降序排列（同日或无日期时保持数组靠后者优先，符合 Google Patents 时间正序习惯）
    let mut ordered: Vec<(usize, &LegalEvent)> = events.iter().enumerate().collect();
    ordered.sort_by(|(idx_a, a), (idx_b, b)| {
        b.date
            .trim()
            .cmp(a.date.trim())
            .then_with(|| idx_b.cmp(idx_a))
    });

    let mut matched_status = LegalStatus::Unknown;
    let mut matched_label = "未知";
    for (_, ev) in &ordered {
        let combined = format!("{} {}", ev.title, ev.description);
        let parsed = LegalStatus::from_str_lossy(&combined);
        if parsed != LegalStatus::Unknown {
            matched_status = parsed;
            matched_label = legal_status_cn_label(parsed, &combined);
            break;
        }
    }

    let mut seen_event_keys: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut event_parts: Vec<String> = Vec::new();
    for (_, ev) in &ordered {
        let use_desc = ev.title.trim().is_empty()
            || (!ev.description.trim().is_empty()
                && ev.title.trim().len() <= 6
                && ev.description.trim() != ev.title.trim());
        let label = if use_desc {
            ev.description.trim()
        } else {
            ev.title.trim()
        };
        if label.is_empty() {
            continue;
        }
        let formatted = if ev.date.trim().is_empty() {
            label.to_string()
        } else {
            format!("{} ({})", label, ev.date.trim())
        };
        let norm_key = formatted.to_ascii_lowercase();
        if seen_event_keys.insert(norm_key) {
            event_parts.push(formatted);
            if event_parts.len() >= 3 {
                break;
            }
        }
    }

    let summary = if matched_label != "未知" {
        if event_parts.is_empty() {
            matched_label.to_string()
        } else {
            format!(
                "{} ({}) — {}",
                matched_label,
                matched_status.as_str(),
                event_parts.join("; ")
            )
        }
    } else {
        event_parts.join("; ")
    };

    (matched_status, matched_label, summary)
}

/// 清理并去重历史存量 `legal_status` 中的重复事件项（如 `Patent grant (2024-06-14); Patent grant (2024-06-14)`）
pub(crate) fn dedup_legal_status_summary(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let (prefix, events_part) = if let Some((lhs, rhs)) = trimmed.split_once(" — ") {
        (Some(lhs.trim()), rhs.trim())
    } else {
        (None, trimmed)
    };
    let mut seen = std::collections::HashSet::new();
    let mut unique = Vec::new();
    for seg in events_part.split([';', '；']) {
        let s = seg.trim();
        if s.is_empty() {
            continue;
        }
        if seen.insert(s.to_ascii_lowercase()) {
            unique.push(s);
        }
    }
    let joined = unique.join("; ");
    match prefix {
        Some(p) if !joined.is_empty() => format!("{p} — {joined}"),
        Some(p) => p.to_string(),
        None => joined,
    }
}

/// 从法律事件推断当前状态 / Infer current status from legal events
fn infer_current_status(events: &[LegalEvent]) -> String {
    let (_, label, _) = map_google_patents_events_to_status(events);
    label.to_string()
}

#[cfg(test)]
mod patent_image_proxy_tests {
    use super::{
        allowed_patent_image_mime, image_body_can_accept_chunk,
        image_content_length_is_within_limit, validate_patent_image_url, MAX_PATENT_IMAGE_BYTES,
    };

    #[test]
    fn accepts_allowlisted_https_url_and_preserves_path_and_query() {
        let url = validate_patent_image_url(
            "https://patentimages.storage.googleapis.com/path/image.png?download=1",
        )
        .expect("allowlisted HTTPS URL should be valid");

        assert_eq!(
            url.as_str(),
            "https://patentimages.storage.googleapis.com/path/image.png?download=1"
        );
    }

    #[test]
    fn accepts_case_insensitive_allowlisted_host() {
        assert!(
            validate_patent_image_url("https://PATENTIMAGES.STORAGE.GOOGLEAPIS.COM/image.png")
                .is_ok()
        );
    }

    #[test]
    fn rejects_host_spoofing_variants() {
        for url in [
            "https://patentimages.storage.googleapis.com.evil.example/image.png",
            "https://attacker@patentimages.storage.googleapis.com/image.png",
            "https://patentimages.storage.googleapis.com@attacker.example/image.png",
        ] {
            assert!(
                validate_patent_image_url(url).is_err(),
                "should reject {url}"
            );
        }
    }

    #[test]
    fn rejects_non_https_non_default_port_and_invalid_urls() {
        for url in [
            "http://patentimages.storage.googleapis.com/image.png",
            "https://patentimages.storage.googleapis.com:8443/image.png",
            "not a URL",
        ] {
            assert!(
                validate_patent_image_url(url).is_err(),
                "should reject {url}"
            );
        }
    }

    #[test]
    fn accepts_allowed_image_mime_types_case_insensitively_with_parameters() {
        assert_eq!(
            allowed_patent_image_mime(Some("IMAGE/JPEG; charset=binary")),
            Some("image/jpeg")
        );
        assert_eq!(
            allowed_patent_image_mime(Some(" image/WEBP ; q=1 ")),
            Some("image/webp")
        );
    }

    #[test]
    fn rejects_missing_and_unsafe_image_mime_types() {
        for content_type in [None, Some("image/svg+xml"), Some("text/html")] {
            assert_eq!(
                allowed_patent_image_mime(content_type),
                None,
                "should reject {content_type:?}"
            );
        }
    }

    #[test]
    fn rejects_content_length_larger_than_image_limit() {
        assert!(image_content_length_is_within_limit(Some(
            MAX_PATENT_IMAGE_BYTES as u64
        )));
        assert!(!image_content_length_is_within_limit(Some(
            MAX_PATENT_IMAGE_BYTES as u64 + 1
        )));
        assert!(image_content_length_is_within_limit(None));
    }

    #[test]
    fn rejects_streams_that_exceed_image_limit() {
        assert!(image_body_can_accept_chunk(MAX_PATENT_IMAGE_BYTES - 1, 1));
        assert!(!image_body_can_accept_chunk(MAX_PATENT_IMAGE_BYTES, 1));
    }

    #[test]
    fn test_chinese_title_preserved_against_english_overwrite() {
        let db = crate::db::Database::init(":memory:").expect("in-memory db");
        let p_zh = crate::patent::Patent {
            id: "test-id-1".to_string(),
            patent_number: "CN119999999A".to_string(),
            title: "一种合成测试装置".to_string(),
            abstract_text: "测试摘要".to_string(),
            description: String::new(),
            claims: String::new(),
            applicant: "测试申请人".to_string(),
            inventor: "测试发明人".to_string(),
            filing_date: "2024-01-01".to_string(),
            publication_date: "2024-06-01".to_string(),
            grant_date: None,
            ipc_codes: String::new(),
            cpc_codes: String::new(),
            priority_date: String::new(),
            country: "CN".to_string(),
            kind_code: "A".to_string(),
            family_id: None,
            legal_status: String::new(),
            citations: "[]".to_string(),
            cited_by: "[]".to_string(),
            source: "test".to_string(),
            raw_json: "{}".to_string(),
            created_at: String::new(),
            images: "[]".to_string(),
            pdf_url: String::new(),
        };
        let id1 = db.insert_patent(&p_zh).expect("insert zh");

        // 尝试用同号英文标题覆盖
        let mut p_en = p_zh.clone();
        p_en.id = "new-temp-id".to_string();
        p_en.title = "A synthetic test device".to_string();
        let id2 = db.insert_patent(&p_en).expect("insert en");
        assert_eq!(id1, id2);

        // 验证已有中文标题未被英文冲掉
        let loaded = db.get_patent(&id1).expect("get").expect("found");
        assert_eq!(loaded.title, "一种合成测试装置");

        // 验证 update_patent_title 正常更新
        db.update_patent_title(&id1, "更新后的中文标题")
            .expect("update");
        let loaded2 = db.get_patent(&id1).expect("get").expect("found");
        assert_eq!(loaded2.title, "更新后的中文标题");
    }

    #[test]
    fn google_patents_legal_events_map_expired_and_withdrawn_to_fto_safe_green() {
        use crate::ai::fto_scanner::{evaluate_patent_fto, is_patent_inactive};
        use crate::search::providers::epo_ops::LegalStatus;

        let expired_json = serde_json::json!({
            "legal_events": [
                { "date": "2018-03-01", "title": "Application granted", "description": "Granted" },
                { "date": "2024-05-15", "title": "FP", "description": "Expired due to non-payment of maintenance fee" }
            ]
        });
        let expired_events = super::parse_google_patents_legal_events(&expired_json);
        let (st_exp, label_exp, summary_exp) =
            super::map_google_patents_events_to_status(&expired_events);
        assert_eq!(st_exp, LegalStatus::Expired);
        assert_eq!(label_exp, "已失效");
        assert!(is_patent_inactive(&summary_exp));

        let patent_exp = crate::patent::Patent {
            patent_number: "US10000001B2".to_string(),
            title: "Magnetic valve".to_string(),
            claims: "1. A magnetic valve comprising a coil and double bellows.".to_string(),
            legal_status: summary_exp,
            ..Default::default()
        };
        let fto_exp = evaluate_patent_fto(
            &patent_exp,
            "A magnetic valve comprising a coil and double bellows.",
        );
        assert_eq!(fto_exp.risk_level, "safe_green");

        let withdrawn_json = serde_json::json!({
            "legal_events": [
                { "date": "2023-02-01", "title": "Substantive examination", "description": "Under exam" },
                { "date": "2025-01-10", "title": "Legal event", "description": "Application withdrawn by applicant" }
            ]
        });
        let withdrawn_events = super::parse_google_patents_legal_events(&withdrawn_json);
        let (st_wd, label_wd, summary_wd) =
            super::map_google_patents_events_to_status(&withdrawn_events);
        assert_eq!(st_wd, LegalStatus::Rejected);
        assert_eq!(label_wd, "撤回");
        assert!(is_patent_inactive(&summary_wd));

        let active_json = serde_json::json!({
            "legal_events": [
                { "date": "2021-06-01", "title": "Application granted", "description": "Patent granted" },
                { "date": "2024-06-01", "title": "FP", "description": "Fee payment year 4" }
            ]
        });
        let active_events = super::parse_google_patents_legal_events(&active_json);
        let (st_act, label_act, summary_act) =
            super::map_google_patents_events_to_status(&active_events);
        assert_eq!(st_act, LegalStatus::Active);
        assert_eq!(label_act, "有效");
        assert!(!is_patent_inactive(&summary_act));
    }

    #[tokio::test]
    async fn manual_legal_status_update_persists_and_normalizes() {
        let state = crate::common::init_app_state(":memory:").expect("init app state");
        let patent = crate::patent::Patent {
            id: "pat-legal-1".to_string(),
            patent_number: "CN118888888A".to_string(),
            title: "测试专利".to_string(),
            abstract_text: "摘要".to_string(),
            legal_status: "审查中".to_string(),
            ..Default::default()
        };
        state.db.insert_patent(&patent).expect("insert patent");

        let resp = super::api_update_patent_legal_status(
            axum::extract::State(state.clone()),
            axum::extract::Path("CN118888888A".to_string()),
            axum::Json(super::UpdateLegalStatusRequest {
                legal_status: "Withdrawn".to_string(),
            }),
        )
        .await;
        assert_eq!(resp.0["status"], "ok");
        assert_eq!(resp.0["normalized_status"], "Rejected");
        assert_eq!(resp.0["badge_color"], "green");

        let loaded = state
            .db
            .get_patent("CN118888888A")
            .expect("db get")
            .expect("patent exists");
        assert_eq!(loaded.legal_status, "Withdrawn");
        assert!(crate::ai::fto_scanner::is_patent_inactive(
            &loaded.legal_status
        ));
    }

    #[test]
    fn dedup_legal_status_summary_removes_duplicate_events_preserving_order() {
        let dirty = "有效 (Active) — Patent grant (2024-06-14); Patent grant (2024-06-14); Publication (2024-06-14)";
        assert_eq!(
            super::dedup_legal_status_summary(dirty),
            "有效 (Active) — Patent grant (2024-06-14); Publication (2024-06-14)"
        );
        let events = vec![
            crate::patent::LegalEvent {
                date: "2024-06-14".into(),
                title: "Patent grant".into(),
                description: "Patent grant".into(),
            },
            crate::patent::LegalEvent {
                date: "2024-06-14".into(),
                title: "Patent grant".into(),
                description: "Patent grant".into(),
            },
            crate::patent::LegalEvent {
                date: "2016-05-04".into(),
                title: "Substantive examination".into(),
                description: "Substantive examination".into(),
            },
        ];
        let (st, _, summary) = super::map_google_patents_events_to_status(&events);
        assert_eq!(st, crate::search::providers::epo_ops::LegalStatus::Active);
        assert_eq!(summary.matches("Patent grant (2024-06-14)").count(), 1);
    }

    #[tokio::test]
    async fn numeral_consistency_check_resolves_patent_number_and_blocks_zero_numeral_false_pass() {
        let state = crate::common::init_app_state(":memory:").expect("init app state");
        let patent = crate::patent::Patent {
            id: "num-check-demo".into(),
            patent_number: "CN99990002U".into(),
            title: "双流道冷却电机".into(),
            claims: "1. 一种双流道冷却电机，其特征在于包括定子铁芯(10)和螺旋冷却流道(20)。".into(),
            description:
                "具体实施方式：定子铁芯(10)外周环绕螺旋冷却流道(20)，导流罩(30)套设于端部。".into(),
            ..Default::default()
        };
        state.db.insert_patent(&patent).expect("insert");

        // 1) 传入专利号时应自动解析本地全文并提取到真实附图标号（> 0）
        let resolved_resp = super::api_ai_numeral_consistency_check(
            axum::extract::State(state.clone()),
            axum::Json(serde_json::json!({
                "claims_text": "",
                "description_text": "CN99990002U"
            })),
        )
        .await;
        assert_eq!(resolved_resp.0["status"], "ok");
        assert_eq!(resolved_resp.0["resolved_patent_number"], "CN99990002U");
        assert!(
            resolved_resp.0["total_numerals"].as_u64().unwrap_or(0) >= 2,
            "应从解析后的本地专利全文提取标号: {}",
            resolved_resp.0
        );
        assert_eq!(resolved_resp.0["insufficient_input"], false);

        // 2) 负面反作弊测试：传入未收录专利号或无标号文本时，严禁返回 passed=true 假绿标
        let empty_resp = super::api_ai_numeral_consistency_check(
            axum::extract::State(state),
            axum::Json(serde_json::json!({
                "claims_text": "",
                "description_text": "CN99999999X"
            })),
        )
        .await;
        assert_eq!(empty_resp.0["status"], "ok");
        assert_eq!(empty_resp.0["total_numerals"], 0);
        assert_eq!(empty_resp.0["insufficient_input"], true);
        assert_eq!(
            empty_resp.0["passed"], false,
            "0 个标号严禁返回 passed=true 误导用户"
        );
    }

    #[tokio::test]
    async fn recommend_similar_uses_fast_local_matches_and_excludes_self_by_number() {
        let state = crate::common::init_app_state(":memory:").expect("init app state");
        let target = crate::patent::Patent {
            id: "pat-sim-target".into(),
            patent_number: "CN90001001B".into(),
            title: "一种旋流煤粉低氮燃烧器及其稳燃喷口".into(),
            abstract_text: "涉及锅炉煤粉旋流低氮燃烧技术。".into(),
            ipc_codes: "F23D 1/00; F23C 7/00".into(),
            applicant: "示例能源研究院".into(),
            filing_date: "2023-05-01".into(),
            ..Default::default()
        };
        // 同公开号不同 UUID 的重复记录（绝对不可推荐为"相似专利"）
        let self_dup = crate::patent::Patent {
            id: "pat-sim-self-dup".into(),
            patent_number: "CN 90001001 B".into(),
            title: "一种旋流煤粉低氮燃烧器及其稳燃喷口".into(),
            ipc_codes: "F23D 1/00".into(),
            ..Default::default()
        };
        let peers = [
            (
                "pat-sim-1",
                "CN90001002A",
                "双级旋流煤粉低氮燃烧器",
                "F23D 1/02",
            ),
            (
                "pat-sim-2",
                "CN90001003A",
                "中心给粉旋流稳燃煤粉喷嘴",
                "F23D 1/00",
            ),
            (
                "pat-sim-3",
                "CN90001004B",
                "锅炉低氮燃烧稳燃风道装置",
                "F23D 14/00",
            ),
            (
                "pat-sim-unrelated",
                "CN90009999A",
                "一种无线蓝牙耳机充电仓结构",
                "H04R 1/10",
            ),
        ];
        state.db.insert_patent(&target).expect("insert target");
        state.db.insert_patent(&self_dup).expect("insert self dup");
        for (id, pn, title, ipc) in peers {
            state
                .db
                .insert_patent(&crate::patent::Patent {
                    id: id.into(),
                    patent_number: pn.into(),
                    title: title.into(),
                    ipc_codes: ipc.into(),
                    applicant: "示例机械厂".into(),
                    filing_date: "2022-08-01".into(),
                    ..Default::default()
                })
                .expect("insert peer");
        }

        let started = std::time::Instant::now();
        let resp = super::api_recommend_similar(
            axum::extract::Path("pat-sim-target".to_string()),
            axum::extract::State(state),
        )
        .await;
        assert!(
            started.elapsed().as_secs() < 2,
            "本地充足相似专利应毫秒级返回，不得阻塞外网搜索"
        );
        assert_eq!(resp.0["source"], "local");
        let arr = resp.0["similar"].as_array().expect("similar array");
        assert_eq!(arr.len(), 3, "应命中 3 件同领域专利: {}", resp.0);
        let pns: Vec<&str> = arr
            .iter()
            .filter_map(|v| v["patent_number"].as_str())
            .collect();
        assert!(!pns.contains(&"CN90001001B"));
        assert!(!pns.contains(&"CN 90001001 B"));
        assert!(!pns.contains(&"CN90009999A"));
    }

    #[tokio::test]
    async fn backfill_endpoints_degrade_fast_when_bulk_write_active() {
        let state = crate::common::init_app_state(":memory:").expect("init app state");
        let initial = super::api_patents_backfill_status(axum::extract::State(state.clone())).await;
        assert_eq!(initial.0["status"], "ok");

        let _bulk_guard = state.db.begin_bulk_write();
        assert!(state.db.is_bulk_write_active());

        let t0 = std::time::Instant::now();
        let busy_status =
            super::api_patents_backfill_status(axum::extract::State(state.clone())).await;
        assert!(
            t0.elapsed().as_millis() < 200,
            "backfill-status 降级须 <200ms"
        );
        assert_eq!(busy_status.0["status"], "busy");
        assert_eq!(busy_status.0["bulk_write_active"], true);
        assert_eq!(busy_status.0["stale"], true);

        let t1 = std::time::Instant::now();
        let busy_index =
            super::api_patents_backfill_index(axum::extract::State(state.clone()), None).await;
        assert!(
            t1.elapsed().as_millis() < 200,
            "backfill-index 降级须 <200ms"
        );
        assert_eq!(busy_index.0["status"], "busy");
        assert_eq!(busy_index.0["bulk_write_active"], true);
        assert_eq!(busy_index.0["processed"], 0);
    }
}
