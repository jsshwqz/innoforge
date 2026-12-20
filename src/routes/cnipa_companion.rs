//! 国知局伴侣工作流接口（方案 A：检索式直达 + 方案 B：Chrome/Edge 伴侣插件收录）
//!
//! - `POST /api/patents/cnipa-query`：根据技术调研条件生成国知局（PSS / 中文高级检索）标准检索式与官方直达 URL。
//! - `POST /api/patents/clip`：接收 Chrome/Edge 伴侣插件从国知局/Google Patents 当前页面收录的著录/摘要/权利要求/法律状态，幂等合并入库并补建全文/向量索引。
//! - `GET /api/patents/cnipa-clipper.zip`：将仓内 `tools/cnipa-clipper/` 实时打包为 ZIP 供用户在浏览器直接下载加载。

use crate::patent::{canonical_patent_key, Patent};
use crate::routes::AppState;
use axum::body::Body;
use axum::extract::State;
use axum::http::{Response, StatusCode};
use axum::response::Json;
use rust_embed::Embed;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const MAX_CLIP_BATCH: usize = 200;
const MAX_QUERY_TERMS: usize = 8;

const PSS_ADVANCED_URL: &str = "https://pss-system.cponline.cnipa.gov.cn/conventionalSearch";
const PSS_COMMAND_URL: &str = "https://pss-system.cponline.cnipa.gov.cn/commandSearch";
const EPUB_SEARCH_URL: &str = "https://epub.cnipa.gov.cn/";

#[derive(Embed)]
#[folder = "tools/cnipa-clipper/"]
struct CnipaClipperAssets;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CnipaQueryRequest {
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub search_type: Option<String>,
    #[serde(default)]
    pub ipc: Option<String>,
    #[serde(default)]
    pub applicant: Option<String>,
    #[serde(default)]
    pub inventor: Option<String>,
    #[serde(default)]
    pub date_from: Option<String>,
    #[serde(default)]
    pub date_to: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CnipaUrls {
    pub pss_advanced: String,
    pub pss_command: String,
    pub epub_search: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CnipaQueryResponse {
    pub status: String,
    pub pss_expression: String,
    pub cnipa_cn_expression: String,
    pub epub_keyword: String,
    pub terms: Vec<String>,
    pub ipc_codes: Vec<String>,
    pub urls: CnipaUrls,
    pub tips: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClippedPatentInput {
    #[serde(default)]
    pub patent_number: String,
    #[serde(default)]
    pub application_number: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub abstract_text: String,
    #[serde(default)]
    pub claims: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub applicant: String,
    #[serde(default)]
    pub inventor: String,
    #[serde(default)]
    pub filing_date: String,
    #[serde(default)]
    pub publication_date: String,
    #[serde(default)]
    pub grant_date: Option<String>,
    #[serde(default)]
    pub ipc_codes: Option<Value>,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub kind_code: String,
    #[serde(default)]
    pub legal_status: String,
    #[serde(default)]
    pub images: Option<Vec<String>>,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub pdf_url: String,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClipPatentsRequest {
    #[serde(default)]
    pub patents: Vec<ClippedPatentInput>,
    #[serde(default)]
    pub collection_id: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClippedSavedSummary {
    pub id: String,
    pub patent_number: String,
    pub title: String,
    pub detail_url: String,
}

fn sanitize_term(raw: &str) -> String {
    raw.chars()
        .filter(|&c| {
            !c.is_control()
                && !matches!(
                    c,
                    '"' | '\''
                        | '('
                        | ')'
                        | '（'
                        | '）'
                        | '='
                        | '<'
                        | '>'
                        | '['
                        | ']'
                        | '{'
                        | '}'
                        | '\\'
                )
        })
        .collect::<String>()
        .trim()
        .to_string()
}

fn looks_like_patent_number(raw: &str) -> bool {
    let clean: String = raw
        .trim()
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.')
        .collect();
    if clean.len() < 7 || clean.len() > 24 {
        return false;
    }
    let prefixes = ["CN", "ZL", "US", "EP", "WO", "JP", "KR", "TW", "HK"];
    if prefixes.iter().any(|p| {
        clean
            .strip_prefix(p)
            .is_some_and(|rest| rest.chars().filter(|c| c.is_ascii_digit()).count() >= 6)
    }) {
        return true;
    }
    let digit_count = clean.chars().filter(|c| c.is_ascii_digit()).count();
    digit_count >= 8
        && clean
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == 'X')
}

fn normalize_cnipa_dot_date(raw: Option<&str>) -> Option<String> {
    let text = raw?.trim();
    if text.is_empty() {
        return None;
    }
    let digits: Vec<char> = text.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 8 {
        return None;
    }
    let y: String = digits[0..4].iter().collect();
    let m: String = digits[4..6].iter().collect();
    let d: String = digits[6..8].iter().collect();
    let m_num: u32 = m.parse().ok()?;
    let d_num: u32 = d.parse().ok()?;
    if !(1..=12).contains(&m_num) || !(1..=31).contains(&d_num) {
        return None;
    }
    Some(format!("{y}.{m}.{d}"))
}

fn normalize_iso_date(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let parts: Vec<&str> = trimmed
        .split(['.', '-', '/', '年', '月', '日'])
        .filter(|s| !s.trim().is_empty())
        .collect();
    if parts.len() >= 3 && parts[0].chars().filter(|c| c.is_ascii_digit()).count() == 4 {
        let y: String = parts[0]
            .chars()
            .filter(|c| c.is_ascii_digit())
            .take(4)
            .collect();
        if let (Ok(m), Ok(d)) = (
            parts[1].trim().parse::<u32>(),
            parts[2].trim().parse::<u32>(),
        ) {
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                return format!("{y}-{m:02}-{d:02}");
            }
        }
    }
    let digits: Vec<char> = trimmed.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 8 {
        let y: String = digits[0..4].iter().collect();
        let m: String = digits[4..6].iter().collect();
        let d: String = digits[6..8].iter().collect();
        return format!("{y}-{m}-{d}");
    }
    trimmed.to_string()
}

fn format_ipc_for_cnipa(raw: Option<&str>) -> Vec<String> {
    let Some(text) = raw else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for part in text.split([',', '，', ';', '；', '、', ' ', '\t', '\n']) {
        let cleaned: String = part
            .trim()
            .to_uppercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '/' || *c == '*')
            .collect();
        if cleaned.len() < 3
            || !cleaned
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
        {
            continue;
        }
        let expr_code = if !cleaned.contains('/') && !cleaned.ends_with('*') && cleaned.len() <= 4 {
            format!("{cleaned}*")
        } else {
            cleaned
        };
        if seen.insert(expr_code.clone()) {
            out.push(expr_code);
        }
    }
    out
}

fn split_keyword_groups(query: &str) -> (Vec<Vec<String>>, Vec<String>) {
    let mut and_groups: Vec<Vec<String>> = Vec::new();
    let mut flat_terms: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // 先把中文分隔符与 `AND` 规范拆开，保留显式 `OR` / `|` 同义词组
    let normalized = query
        .replace(['，', '；', ';', '、', '\t', '\n'], " ")
        .replace('|', " OR ");

    let mut current_group: Vec<String> = Vec::new();
    let mut expect_or = false;

    for raw_tok in normalized.split_whitespace() {
        let upper = raw_tok.to_ascii_uppercase();
        if upper == "AND" || raw_tok == "+" {
            if !current_group.is_empty() {
                and_groups.push(std::mem::take(&mut current_group));
            }
            expect_or = false;
            continue;
        }
        if upper == "OR" {
            expect_or = true;
            continue;
        }
        for sub in raw_tok.split(',') {
            let term = sanitize_term(sub);
            if term.is_empty() {
                continue;
            }
            if expect_or && !current_group.is_empty() {
                if !current_group.contains(&term) {
                    current_group.push(term.clone());
                }
                expect_or = false;
            } else {
                if !current_group.is_empty() {
                    and_groups.push(std::mem::take(&mut current_group));
                }
                current_group.push(term.clone());
            }
            if seen.insert(term.clone()) && flat_terms.len() < MAX_QUERY_TERMS {
                flat_terms.push(term);
            }
            if flat_terms.len() >= MAX_QUERY_TERMS {
                break;
            }
        }
        if flat_terms.len() >= MAX_QUERY_TERMS {
            break;
        }
    }
    if !current_group.is_empty() {
        and_groups.push(current_group);
    }
    (and_groups, flat_terms)
}

/// 根据检索条件构建国知局标准检索式（PSS 命令式 + 中文高级字段式 + 官方入口 URL）
pub fn build_cnipa_query_expression(req: &CnipaQueryRequest) -> CnipaQueryResponse {
    let query_trimmed = req.query.trim();
    let search_type = req
        .search_type
        .as_deref()
        .unwrap_or("auto")
        .trim()
        .to_ascii_lowercase();

    let mut pss_clauses: Vec<String> = Vec::new();
    let mut cn_clauses: Vec<String> = Vec::new();
    let mut terms: Vec<String> = Vec::new();
    let mut tips: Vec<String> = Vec::new();

    if !query_trimmed.is_empty() {
        if search_type == "patent_number"
            || (search_type == "auto" && looks_like_patent_number(query_trimmed))
        {
            let norm: String = query_trimmed
                .to_uppercase()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '.')
                .collect();
            let norm = norm
                .strip_prefix("ZL")
                .map(|s| format!("CN{s}"))
                .unwrap_or(norm);
            if !norm.is_empty() {
                pss_clauses.push(format!("(PN=({norm}) OR AN=({norm}))"));
                cn_clauses.push(format!("(公开（公告）号=({norm}) OR 申请号=({norm}))"));
                terms.push(norm);
            }
        } else if search_type == "applicant" {
            let clean = sanitize_term(query_trimmed);
            if !clean.is_empty() {
                pss_clauses.push(format!("PA=({clean})"));
                cn_clauses.push(format!("申请人=({clean})"));
                terms.push(clean);
            }
        } else if search_type == "inventor" {
            let clean = sanitize_term(query_trimmed);
            if !clean.is_empty() {
                pss_clauses.push(format!("IN=({clean})"));
                cn_clauses.push(format!("发明人=({clean})"));
                terms.push(clean);
            }
        } else {
            let (groups, flat) = split_keyword_groups(query_trimmed);
            for grp in groups {
                if grp.is_empty() {
                    continue;
                }
                let joined = grp.join(" OR ");
                pss_clauses.push(format!("TI,AB,CL=({joined})"));
                cn_clauses.push(format!("名称,摘要,主权项=({joined})"));
            }
            terms = flat;
        }
    }

    if let Some(app) = req
        .applicant
        .as_deref()
        .map(sanitize_term)
        .filter(|s| !s.is_empty())
    {
        pss_clauses.push(format!("PA=({app})"));
        cn_clauses.push(format!("申请人=({app})"));
    }
    if let Some(inv) = req
        .inventor
        .as_deref()
        .map(sanitize_term)
        .filter(|s| !s.is_empty())
    {
        pss_clauses.push(format!("IN=({inv})"));
        cn_clauses.push(format!("发明人=({inv})"));
    }

    let ipc_codes = format_ipc_for_cnipa(req.ipc.as_deref());
    if !ipc_codes.is_empty() {
        let pss_ipc: Vec<String> = ipc_codes.iter().map(|c| format!("IPC=({c})")).collect();
        let cn_ipc: Vec<String> = ipc_codes.iter().map(|c| format!("分类号=({c})")).collect();
        if pss_ipc.len() == 1 {
            pss_clauses.push(pss_ipc[0].clone());
            cn_clauses.push(cn_ipc[0].clone());
        } else {
            pss_clauses.push(format!("({})", pss_ipc.join(" OR ")));
            cn_clauses.push(format!("({})", cn_ipc.join(" OR ")));
        }
    }

    let df = normalize_cnipa_dot_date(req.date_from.as_deref());
    let dt = normalize_cnipa_dot_date(req.date_to.as_deref());
    match (df, dt) {
        (Some(from), Some(to)) => {
            pss_clauses.push(format!("(PD>=({from}) AND PD<=({to}))"));
            cn_clauses.push(format!(
                "(公开（公告）日>=({from}) AND 公开（公告）日<=({to}))"
            ));
        }
        (Some(from), None) => {
            pss_clauses.push(format!("PD>=({from})"));
            cn_clauses.push(format!("公开（公告）日>=({from})"));
        }
        (None, Some(to)) => {
            pss_clauses.push(format!("PD<=({to})"));
            cn_clauses.push(format!("公开（公告）日<=({to})"));
        }
        (None, None) => {}
    }

    if let Some(country) = req
        .country
        .as_deref()
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| s.len() == 2 && s.chars().all(|c| c.is_ascii_alphabetic()))
    {
        pss_clauses.push(format!("CC=({country})"));
        cn_clauses.push(format!("公开（公告）国家/地区=({country})"));
    }

    if pss_clauses.is_empty() {
        tips.push("请在上方输入关键词、专利号、IPC 或日期范围后再同步检索式。".to_string());
    } else {
        tips.push(
            "登录国知局「命令检索 / 高级检索」后直接粘贴下方检索式；查全时可用 OR 补充同义词。"
                .to_string(),
        );
        tips.push("结果少批直接点浏览器伴侣插件一键收录，大批量（百件以上）可在国知局导出表格后到本页底部批量导入。".to_string());
    }

    let epub_keyword = if !terms.is_empty() {
        terms.join(" ")
    } else {
        sanitize_term(query_trimmed)
    };

    CnipaQueryResponse {
        status: "ok".to_string(),
        pss_expression: pss_clauses.join(" AND "),
        cnipa_cn_expression: cn_clauses.join(" AND "),
        epub_keyword,
        terms,
        ipc_codes,
        urls: CnipaUrls {
            pss_advanced: PSS_ADVANCED_URL.to_string(),
            pss_command: PSS_COMMAND_URL.to_string(),
            epub_search: EPUB_SEARCH_URL.to_string(),
        },
        tips,
    }
}

/// `POST /api/patents/cnipa-query` — 生成国知局标准检索式与直达链接
pub async fn api_build_cnipa_query(Json(req): Json<CnipaQueryRequest>) -> Json<CnipaQueryResponse> {
    Json(build_cnipa_query_expression(&req))
}

fn infer_country_and_kind(
    patent_number: &str,
    raw_country: &str,
    raw_kind: &str,
) -> (String, String) {
    let country = if !raw_country.trim().is_empty() {
        raw_country.trim().to_ascii_uppercase()
    } else {
        let prefix: String = patent_number
            .trim()
            .to_ascii_uppercase()
            .chars()
            .take(2)
            .collect();
        if prefix.len() == 2 && prefix.chars().all(|c| c.is_ascii_alphabetic()) {
            if prefix == "ZL" {
                "CN".to_string()
            } else {
                prefix
            }
        } else {
            "CN".to_string()
        }
    };

    let kind_code = if !raw_kind.trim().is_empty() {
        raw_kind.trim().to_ascii_uppercase()
    } else {
        let upper = patent_number.trim().to_ascii_uppercase();
        let chars: Vec<char> = upper.chars().collect();
        let len = chars.len();
        if len >= 2 && chars[len - 1].is_ascii_digit() && chars[len - 2].is_ascii_alphabetic() {
            chars[len - 2..].iter().collect()
        } else if len >= 1 && chars[len - 1].is_ascii_alphabetic() {
            chars[len - 1].to_string()
        } else {
            String::new()
        }
    };

    (country, kind_code)
}

fn sanitize_clipped_legal_status(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let noise = [
        "同族",
        "引证",
        "附图",
        "全文",
        "权利要求",
        "说明书",
        "著录项目",
        "PDF",
        "查看",
        "详情",
        "下载",
    ];
    let upper = trimmed.to_ascii_uppercase();
    if noise.iter().any(|n| *n == trimmed || *n == upper) {
        String::new()
    } else {
        trimmed.to_string()
    }
}

fn normalize_ipc_json(val: Option<&Value>) -> String {
    let mut codes: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    match val {
        Some(Value::Array(arr)) => {
            for item in arr {
                if let Some(s) = item.as_str() {
                    for part in s.split([';', '；', ',', '，', '\n', '\t']) {
                        let clean = part.trim().to_ascii_uppercase().replace(' ', "");
                        if !clean.is_empty() && seen.insert(clean.clone()) {
                            codes.push(clean);
                        }
                    }
                }
            }
        }
        Some(Value::String(s)) => {
            for part in s.split([';', '；', ',', '，', '\n', '\t']) {
                let clean = part.trim().to_ascii_uppercase().replace(' ', "");
                if !clean.is_empty() && seen.insert(clean.clone()) {
                    codes.push(clean);
                }
            }
        }
        _ => {}
    }

    if codes.is_empty() {
        "[]".to_string()
    } else {
        serde_json::to_string(&codes).unwrap_or_else(|_| "[]".to_string())
    }
}

/// Strict image URL validator for stored/rendered patent drawings (#326).
/// Allows only HTTP(S) URLs without quotes/angle-brackets/whitespace/control chars,
/// or base64-encoded bitmap data URIs (`png`/`jpeg`/`jpg`/`webp`/`gif`).
/// Explicitly rejects `data:image/svg+xml` and attribute-escape payloads.
pub(crate) fn is_safe_image_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '\\'))
    {
        return false;
    }
    if let Some(rest) = trimmed.strip_prefix("data:image/") {
        let lower = rest.to_ascii_lowercase();
        let b64 = if let Some(v) = lower.strip_prefix("png;base64,") {
            Some(v)
        } else if let Some(v) = lower.strip_prefix("jpeg;base64,") {
            Some(v)
        } else if let Some(v) = lower.strip_prefix("jpg;base64,") {
            Some(v)
        } else if let Some(v) = lower.strip_prefix("webp;base64,") {
            Some(v)
        } else {
            lower.strip_prefix("gif;base64,")
        };
        let Some(payload) = b64 else {
            return false;
        };
        return !payload.is_empty()
            && payload
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='));
    }
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        return reqwest::Url::parse(trimmed)
            .map(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some())
            .unwrap_or(false);
    }
    false
}

/// Filter a JSON array string of image URLs so only safe entries remain (#326).
pub(crate) fn sanitize_image_urls_json(raw: &str) -> String {
    const MAX_IMAGES: usize = 50;
    const MAX_IMAGE_STR_LEN: usize = 2_000_000;

    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "[]".to_string();
    }
    let Ok(serde_json::Value::Array(items)) = serde_json::from_str::<serde_json::Value>(trimmed)
    else {
        return "[]".to_string();
    };
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for item in items {
        let Some(s) = item.as_str() else {
            continue;
        };
        let s = s.trim();
        if s.len() > MAX_IMAGE_STR_LEN || !is_safe_image_url(s) {
            continue;
        }
        if seen.insert(s.to_string()) {
            out.push(s.to_string());
        }
        if out.len() >= MAX_IMAGES {
            break;
        }
    }
    serde_json::to_string(&out).unwrap_or_else(|_| "[]".to_string())
}

fn normalize_clipped_images(raw: Option<&[String]>) -> String {
    const MAX_IMAGES: usize = 20;
    const MAX_IMAGE_STR_LEN: usize = 500_000;

    let Some(items) = raw else {
        return "[]".to_string();
    };
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for entry in items {
        let trimmed = entry.trim();
        if trimmed.is_empty() || trimmed.len() > MAX_IMAGE_STR_LEN || !is_safe_image_url(trimmed) {
            continue;
        }
        if seen.insert(trimmed.to_string()) {
            out.push(trimmed.to_string());
        }
        if out.len() >= MAX_IMAGES {
            break;
        }
    }
    serde_json::to_string(&out).unwrap_or_else(|_| "[]".to_string())
}

fn normalize_clipped_number(raw: &str) -> String {
    let trimmed = raw
        .trim()
        .to_ascii_uppercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>();
    if let Some(rest) = trimmed.strip_prefix("ZL") {
        format!("CN{rest}")
    } else {
        trimmed
    }
}

/// `POST /api/patents/clip` — Chrome/Edge 伴侣插件一键收录专利至本机库
pub async fn api_clip_patents(
    State(s): State<AppState>,
    Json(req): Json<ClipPatentsRequest>,
) -> Json<Value> {
    if req.patents.is_empty() {
        return Json(json!({
            "status": "error",
            "imported": 0,
            "message": "未收到可收录的专利数据"
        }));
    }
    if req.patents.len() > MAX_CLIP_BATCH {
        return Json(json!({
            "status": "error",
            "imported": 0,
            "message": format!("单次最多收录 {} 件专利，当前传入 {} 件，请分批或使用导出表格批量导入", MAX_CLIP_BATCH, req.patents.len())
        }));
    }

    let mut seen_keys: HashSet<String> = HashSet::new();
    let mut normalized_patents: Vec<Patent> = Vec::new();
    let mut skipped = 0usize;
    let clipped_at = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();

    for item in &req.patents {
        let primary_num = normalize_clipped_number(&item.patent_number);
        let app_num = normalize_clipped_number(&item.application_number);
        let chosen_num = if !primary_num.is_empty() {
            primary_num
        } else {
            app_num.clone()
        };
        if chosen_num.is_empty() {
            skipped += 1;
            continue;
        }
        let canon = canonical_patent_key(&chosen_num);
        let dedup_key = if canon.is_empty() {
            chosen_num.clone()
        } else {
            canon
        };
        if !seen_keys.insert(dedup_key) {
            skipped += 1;
            continue;
        }

        let (country, kind_code) =
            infer_country_and_kind(&chosen_num, &item.country, &item.kind_code);
        let ipc_codes = normalize_ipc_json(item.ipc_codes.as_ref());
        let filing_date = normalize_iso_date(&item.filing_date);
        let publication_date = normalize_iso_date(&item.publication_date);
        let grant_date = item
            .grant_date
            .as_deref()
            .map(normalize_iso_date)
            .filter(|d| !d.is_empty());
        let source = if item.source.trim().is_empty() {
            "cnipa_clipper".to_string()
        } else {
            item.source.trim().to_string()
        };
        let raw_json = serde_json::to_string(&json!({
            "clipped_from": item.source_url.trim(),
            "application_number": app_num,
            "clipped_at": clipped_at,
        }))
        .unwrap_or_default();

        normalized_patents.push(Patent {
            id: uuid::Uuid::new_v4().to_string(),
            patent_number: chosen_num,
            title: item.title.trim().to_string(),
            abstract_text: item.abstract_text.trim().to_string(),
            description: item.description.trim().to_string(),
            claims: item.claims.trim().to_string(),
            applicant: item.applicant.trim().to_string(),
            inventor: item.inventor.trim().to_string(),
            filing_date,
            publication_date,
            grant_date,
            ipc_codes,
            cpc_codes: String::new(),
            priority_date: String::new(),
            country,
            kind_code,
            family_id: None,
            legal_status: sanitize_clipped_legal_status(&item.legal_status),
            citations: "[]".to_string(),
            cited_by: "[]".to_string(),
            source,
            raw_json,
            created_at: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            images: normalize_clipped_images(item.images.as_deref()),
            pdf_url: item.pdf_url.trim().to_string(),
        });
    }

    if normalized_patents.is_empty() {
        return Json(json!({
            "status": "error",
            "imported": 0,
            "skipped": skipped,
            "message": "所选条目缺少公开号/申请号，无法收录"
        }));
    }

    let numbers: Vec<String> = normalized_patents
        .iter()
        .map(|p| p.patent_number.clone())
        .collect();
    let tags: Vec<String> = req
        .tags
        .unwrap_or_default()
        .into_iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .take(10)
        .collect();
    let collection_id = req
        .collection_id
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty());

    let db = s.db.clone();
    let db_res = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let (imported, chunks, _) =
            db.batch_import_patents_chunked(&normalized_patents, false, "char-tfidf-v2", None)?;
        let saved_rows = db.get_patents_by_numbers(&numbers)?;
        let mut seen_ids = HashSet::new();
        let mut summaries = Vec::new();
        for row in saved_rows {
            if !seen_ids.insert(row.id.clone()) {
                continue;
            }
            for tag in &tags {
                let _ = db.add_tag(&row.id, tag);
            }
            if let Some(col_id) = collection_id.as_deref() {
                let _ = db.add_to_collection(&row.id, col_id);
            }
            summaries.push(ClippedSavedSummary {
                detail_url: format!("/patent/{}", row.id),
                id: row.id,
                patent_number: row.patent_number,
                title: row.title,
            });
        }
        Ok((imported, chunks, summaries))
    })
    .await;

    match db_res {
        Ok(Ok((imported, chunks, saved))) => Json(json!({
            "status": "ok",
            "imported": imported,
            "chunks": chunks,
            "skipped": skipped,
            "saved": saved,
            "message": format!("已收录 {} 件专利至本机创研台（已建全文与向量索引）", imported),
        })),
        Ok(Err(e)) => Json(json!({
            "status": "error",
            "imported": 0,
            "skipped": skipped,
            "message": format!("收录写入数据库失败：{e}"),
        })),
        Err(e) => Json(json!({
            "status": "error",
            "imported": 0,
            "skipped": skipped,
            "message": format!("收录任务执行异常：{e}"),
        })),
    }
}

fn resolve_clipper_default_origin(headers: &axum::http::HeaderMap) -> Option<String> {
    let host = headers
        .get(axum::http::header::HOST)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)?;
    if host.is_empty()
        || host.len() > 255
        || host
            .chars()
            .any(|c| !c.is_ascii_alphanumeric() && !matches!(c, '.' | ':' | '-' | '[' | ']'))
    {
        return None;
    }
    let origin = format!("http://{host}");
    reqwest::Url::parse(&origin)
        .ok()
        .filter(|u| u.host_str().is_some())
        .map(|u| u.origin().ascii_serialization())
}

fn build_clipper_zip_bytes(default_origin: Option<&str>) -> anyhow::Result<Vec<u8>> {
    let mut paths: Vec<String> = CnipaClipperAssets::iter().map(|p| p.to_string()).collect();
    paths.sort();

    if paths.is_empty() {
        anyhow::bail!("伴侣插件资源为空，无法打包");
    }

    let cursor = Cursor::new(Vec::new());
    let mut zip = ZipWriter::new(cursor);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    for rel_path in paths {
        let Some(file) = CnipaClipperAssets::get(&rel_path) else {
            continue;
        };
        let archive_path = format!("cnipa-clipper/{}", rel_path.trim_start_matches('/'));
        zip.start_file(archive_path, options)?;
        let should_rewrite = matches!(
            rel_path.as_str(),
            "background.js" | "content.js" | "popup.js" | "popup.html" | "README.md"
        );
        if should_rewrite {
            if let Some(origin) = default_origin {
                if let Ok(text) = std::str::from_utf8(file.data.as_ref()) {
                    let rewritten = text.replace("http://127.0.0.1:3000", origin);
                    zip.write_all(rewritten.as_bytes())?;
                    continue;
                }
            }
        }
        zip.write_all(file.data.as_ref())?;
    }

    let cursor = zip.finish()?;
    Ok(cursor.into_inner())
}

/// `GET /api/patents/cnipa-clipper.zip` — 实时打包下载 Chrome/Edge 伴侣收录扩展
pub async fn api_download_cnipa_clipper_zip(headers: axum::http::HeaderMap) -> Response<Body> {
    let default_origin = resolve_clipper_default_origin(&headers);
    match build_clipper_zip_bytes(default_origin.as_deref()) {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "application/zip")
            .header(
                "Content-Disposition",
                "attachment; filename=\"innoforge-cnipa-clipper.zip\"",
            )
            .header("Cache-Control", "no-cache")
            .body(Body::from(bytes))
            .unwrap_or_else(|_| Response::new(Body::empty())),
        Err(e) => {
            let err_body = json!({
                "status": "error",
                "message": format!("生成伴侣插件安装包失败：{e}")
            })
            .to_string();
            Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .header("Content-Type", "application/json")
                .body(Body::from(err_body))
                .unwrap_or_else(|_| Response::new(Body::empty()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::init_app_state;
    use axum::body::HttpBody as _;
    use std::io::Read;

    #[test]
    fn build_cnipa_query_builds_keyword_ipc_dates_and_country() {
        let req = CnipaQueryRequest {
            query: "旋流燃烧器 稳燃 OR 低氮".to_string(),
            search_type: Some("auto".to_string()),
            ipc: Some("F23C, F23D1/00".to_string()),
            applicant: None,
            inventor: None,
            date_from: Some("2025-01-01".to_string()),
            date_to: Some("2026-11-26".to_string()),
            country: Some("cn".to_string()),
        };
        let res = build_cnipa_query_expression(&req);
        assert_eq!(res.status, "ok");
        assert!(res.pss_expression.contains("TI,AB,CL=(旋流燃烧器)"));
        assert!(res.pss_expression.contains("TI,AB,CL=(稳燃 OR 低氮)"));
        assert!(res
            .pss_expression
            .contains("(IPC=(F23C*) OR IPC=(F23D1/00))"));
        assert!(res
            .pss_expression
            .contains("(PD>=(2025.01.01) AND PD<=(2026.11.26))"));
        assert!(res.pss_expression.contains("CC=(CN)"));
        assert!(res
            .cnipa_cn_expression
            .contains("名称,摘要,主权项=(旋流燃烧器)"));
        assert!(res.urls.pss_advanced.contains("cnipa.gov.cn"));
    }

    #[test]
    fn build_cnipa_query_detects_synthetic_patent_number_and_multibyte_safety() {
        let req = CnipaQueryRequest {
            query: "ZL990012345A".to_string(),
            search_type: Some("auto".to_string()),
            ..Default::default()
        };
        let res = build_cnipa_query_expression(&req);
        assert!(res.pss_expression.contains("PN=(CN990012345A)"));
        assert!(res.pss_expression.contains("AN=(CN990012345A)"));

        let cjk_punct = CnipaQueryRequest {
            query: "煤粉（双级）=\"稳燃\"，低氮；".to_string(),
            search_type: Some("applicant".to_string()),
            ..Default::default()
        };
        let res2 = build_cnipa_query_expression(&cjk_punct);
        assert!(res2.pss_expression.contains("PA=(煤粉双级稳燃，低氮；)"));
    }

    #[tokio::test]
    async fn download_cnipa_clipper_zip_contains_valid_mv3_manifest() {
        let mut headers = axum::http::HeaderMap::new();
        headers.insert(
            axum::http::header::HOST,
            axum::http::HeaderValue::from_static("192.168.1.8:3921"),
        );
        let resp = api_download_cnipa_clipper_zip(headers).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let content_type = resp
            .headers()
            .get("Content-Type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert_eq!(content_type, "application/zip");

        let mut resp_body = resp.into_body();
        let mut body_bytes = Vec::new();
        while let Some(chunk) = resp_body.data().await {
            body_bytes.extend_from_slice(&chunk.expect("zip chunk"));
        }
        let mut archive = zip::ZipArchive::new(Cursor::new(body_bytes)).expect("valid zip");
        let mut names = Vec::new();
        for idx in 0..archive.len() {
            let entry = archive.by_index(idx).expect("zip entry");
            names.push(entry.name().to_string());
        }
        for required in [
            "cnipa-clipper/manifest.json",
            "cnipa-clipper/background.js",
            "cnipa-clipper/extractor.js",
            "cnipa-clipper/content.js",
            "cnipa-clipper/popup.html",
            "cnipa-clipper/popup.js",
            "cnipa-clipper/README.md",
            "cnipa-clipper/icons/icon48.png",
            "cnipa-clipper/icons/icon128.png",
        ] {
            assert!(
                names.iter().any(|n| n == required),
                "missing {required} in {names:?}"
            );
        }

        let mut manifest_raw = String::new();
        archive
            .by_name("cnipa-clipper/manifest.json")
            .expect("manifest entry")
            .read_to_string(&mut manifest_raw)
            .expect("read manifest");
        let manifest_json: Value = serde_json::from_str(&manifest_raw).expect("manifest json");
        assert_eq!(manifest_json["manifest_version"], 3);

        let mut bg_raw = String::new();
        archive
            .by_name("cnipa-clipper/background.js")
            .expect("background entry")
            .read_to_string(&mut bg_raw)
            .expect("read background.js");
        assert!(bg_raw.contains("http://192.168.1.8:3921"));
        assert!(!bg_raw.contains("http://127.0.0.1:3001"));
    }

    #[test]
    fn image_url_sanitizer_blocks_svg_and_attribute_escape() {
        assert!(is_safe_image_url("https://example.com/fig1.png"));
        assert!(is_safe_image_url("data:image/png;base64,iVBORw0KGgo="));
        assert!(is_safe_image_url("data:image/jpeg;base64,/9j/4AAQ="));
        assert!(!is_safe_image_url("data:image/svg+xml;base64,PHN2Zz4="));
        assert!(!is_safe_image_url(
            "data:image/png;base64,AA\"onclick=alert(1)"
        ));
        assert!(!is_safe_image_url(
            "https://example.com/a.png\"onerror=alert(1)"
        ));
        assert!(!is_safe_image_url("javascript:alert(1)"));
    }

    #[tokio::test]
    async fn clip_patents_persists_synthetic_patent_and_preserves_richer_fields_on_reclip() {
        let tmp = tempfile::NamedTempFile::new().expect("temp db");
        let db_path = tmp.path().to_str().expect("utf8 path");
        let state = init_app_state(db_path).expect("init app state");

        let col_id = uuid::Uuid::new_v4().to_string();
        state
            .db
            .create_collection(&col_id, "国知局测试收藏夹", "测试收藏")
            .expect("create collection");

        let req1 = ClipPatentsRequest {
            patents: vec![ClippedPatentInput {
                patent_number: "CN990088776A".to_string(),
                application_number: "209910088776.1".to_string(),
                title: "一种合成测试型分级燃烧装置".to_string(),
                abstract_text: "通过双通道配风抑制局部高温。".to_string(),
                claims: "1. 一种合成测试型分级燃烧装置，其特征在于包括一次风管。".to_string(),
                applicant: "测试热能工程研究所".to_string(),
                inventor: "张三; 李四".to_string(),
                filing_date: "2099.01.15".to_string(),
                publication_date: "2099.06.20".to_string(),
                ipc_codes: Some(json!(["F23C1/00", "F23D1/00"])),
                legal_status: "实质审查的生效".to_string(),
                source_url: "https://pss-system.cponline.cnipa.gov.cn/detail".to_string(),
                ..Default::default()
            }],
            tags: Some(vec!["国知局收录".to_string()]),
            collection_id: Some(col_id.clone()),
        };

        let Json(res1) = api_clip_patents(State(state.clone()), Json(req1)).await;
        assert_eq!(res1["status"], "ok");
        assert_eq!(res1["imported"], 1);
        let detail_url = res1["saved"][0]["detail_url"].as_str().expect("detail_url");
        assert!(detail_url.starts_with("/patent/"));
        let saved_id = res1["saved"][0]["id"]
            .as_str()
            .expect("saved id")
            .to_string();
        let col_patents = state
            .db
            .get_collection_patents(&col_id)
            .expect("get collection patents");
        assert!(col_patents.iter().any(|p| p.id == saved_id));

        // Re-clip with updated legal_status and empty claims: must preserve claims & update legal_status
        let req2 = ClipPatentsRequest {
            patents: vec![ClippedPatentInput {
                patent_number: "CN 990088776 A".to_string(),
                legal_status: "授权有效".to_string(),
                ..Default::default()
            }],
            tags: None,
            collection_id: None,
        };
        let Json(res2) = api_clip_patents(State(state.clone()), Json(req2)).await;
        assert_eq!(res2["status"], "ok");
        assert_eq!(res2["saved"][0]["id"], saved_id);

        let stored = state
            .db
            .get_patent(&saved_id)
            .expect("get stored")
            .expect("patent exists");
        assert!(stored.claims.contains("一次风管"));
        assert_eq!(stored.legal_status, "授权有效");
        assert_eq!(stored.filing_date, "2099-01-15");
        assert_eq!(stored.images, "[]");
        assert_eq!(sanitize_clipped_legal_status("同族"), "");
        assert_eq!(sanitize_clipped_legal_status("PDF"), "");
        assert_eq!(sanitize_clipped_legal_status("授权有效"), "授权有效");
        assert_eq!(
            normalize_clipped_images(Some(&[
                "https://example.com/fig1.png".to_string(),
                "javascript:alert(1)".to_string(),
                "data:image/jpeg;base64,AAAA".to_string(),
                "https://example.com/fig1.png".to_string(),
            ])),
            r#"["https://example.com/fig1.png","data:image/jpeg;base64,AAAA"]"#
        );

        let tags = state.db.get_patent_tags(&saved_id).expect("tags");
        assert!(tags.contains(&"国知局收录".to_string()));

        // Empty clip rejects cleanly
        let Json(empty_res) =
            api_clip_patents(State(state), Json(ClipPatentsRequest::default())).await;
        assert_eq!(empty_res["status"], "error");
    }
}
