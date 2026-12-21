//! 模块职责：NCBI PubMed 生物医学与医工交叉学术检索源（v0.9.67，免费无 Key E-utilities）。
//! 上游调用者：`src/routes/search.rs::online_chain_providers` 与单源补搜 `/api/search/source`。
//! 模块专属禁区：严禁编造 PMID/DOI；必须显式设 `connect_timeout` + `timeout`，禁 `unwrap()`/`expect()`。

use crate::db::Database;
use crate::patent::Patent;
use crate::search::merge::merged_from;
use crate::search::model::{
    report_excerpt, AttemptReport, AttemptStatus, FailKind, Lang, SearchOutcome, SearchQuery,
    SourceKind,
};
use crate::search::provider::SearchProvider;
use crate::types::search::PatentSummary;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

const ESEARCH_ENDPOINT: &str = "https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esearch.fcgi";
const ESUMMARY_ENDPOINT: &str = "https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esummary.fcgi";
const EFETCH_ENDPOINT: &str = "https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi";
const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(15);
const SOURCE_LABEL: &str = "pubmed";
const MAX_AUTHORS: usize = 5;
pub const PER_PAGE: usize = 10;

/// 解码常见 XML 实体与数字字符引用（纯字符流实现，无裸字节切片）。
pub(crate) fn decode_xml_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '&' {
            if let Some(rel_semi) = chars.iter().skip(i + 1).take(12).position(|c| *c == ';') {
                let ent: String = chars.iter().skip(i + 1).take(rel_semi).collect();
                let decoded = match ent.as_str() {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "nbsp" => Some(' '),
                    s if s.starts_with("#x") || s.starts_with("#X") => s
                        .get(2..)
                        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                        .and_then(char::from_u32),
                    s if s.starts_with('#') => s
                        .get(1..)
                        .and_then(|dec| dec.parse::<u32>().ok())
                        .and_then(char::from_u32),
                    _ => None,
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    i += rel_semi + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// 剥离内联 XML/HTML 标签（如 `<i>`, `<sup>`, `<jats:p>`）并保留正文（不在句号/逗号前插多余空格）。
pub(crate) fn strip_xml_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    let mut need_space = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                if !out.is_empty() && !out.ends_with(' ') {
                    need_space = true;
                }
            }
            _ if !in_tag => {
                if need_space
                    && !ch.is_whitespace()
                    && !matches!(ch, '.' | ',' | ';' | ':' | ')' | ']' | '?' | '!')
                {
                    out.push(' ');
                }
                need_space = false;
                out.push(ch);
            }
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 解析 `<TagName ...>...</TagName>` 内首个匹配的标签属性（如 `Label="..."`）。
pub(crate) fn extract_xml_attr(open_tag_attrs: &str, attr_name: &str) -> Option<String> {
    let needle_dq = format!("{attr_name}=\"");
    if let Some(pos) = open_tag_attrs.find(&needle_dq) {
        let rest = open_tag_attrs.get(pos + needle_dq.len()..)?;
        let end = rest.find('"')?;
        return rest
            .get(..end)
            .map(decode_xml_entities)
            .filter(|s| !s.trim().is_empty());
    }
    let needle_sq = format!("{attr_name}='");
    if let Some(pos) = open_tag_attrs.find(&needle_sq) {
        let rest = open_tag_attrs.get(pos + needle_sq.len()..)?;
        let end = rest.find('\'')?;
        return rest
            .get(..end)
            .map(decode_xml_entities)
            .filter(|s| !s.trim().is_empty());
    }
    None
}

#[derive(Debug, Clone)]
pub struct PubMedReply {
    pub status: u16,
    pub body: String,
}

#[derive(Debug, Clone)]
pub enum PubMedFault {
    Network(String),
}

pub trait PubMedTransport: Send + Sync {
    fn fetch(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<PubMedReply, PubMedFault>> + Send + '_>>;
}

pub struct ReqwestPubMedTransport {
    client: Result<reqwest::Client, String>,
}

impl ReqwestPubMedTransport {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(UPSTREAM_TIMEOUT)
            .user_agent("InnoForge/0.9.101 (Biomedical Academic Search)")
            .build()
            .map_err(|e| format!("PubMed HTTP 客户端初始化失败: {e}"));
        Self { client }
    }
}

impl Default for ReqwestPubMedTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl PubMedTransport for ReqwestPubMedTransport {
    fn fetch(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<PubMedReply, PubMedFault>> + Send + '_>> {
        Box::pin(async move {
            let client = self
                .client
                .as_ref()
                .map_err(|e| PubMedFault::Network(e.clone()))?;
            match client.get(&url).send().await {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let body = resp.text().await.unwrap_or_default();
                    Ok(PubMedReply { status, body })
                }
                Err(e) => Err(PubMedFault::Network(e.to_string())),
            }
        })
    }
}

pub struct PubMedProvider {
    db: Arc<Database>,
    transport: Arc<dyn PubMedTransport>,
}

impl PubMedProvider {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            db,
            transport: Arc::new(ReqwestPubMedTransport::new()),
        }
    }

    pub fn with_transport(db: Arc<Database>, transport: Arc<dyn PubMedTransport>) -> Self {
        Self { db, transport }
    }

    pub fn esearch_url(query: &SearchQuery) -> String {
        let q = urlencoding::encode(query.keyword.trim());
        let retstart = query.page.saturating_sub(1) * PER_PAGE;
        if retstart > 0 {
            format!(
                "{ESEARCH_ENDPOINT}?db=pubmed&term={q}&retmax={PER_PAGE}&retstart={retstart}&retmode=json"
            )
        } else {
            format!("{ESEARCH_ENDPOINT}?db=pubmed&term={q}&retmax={PER_PAGE}&retmode=json")
        }
    }

    pub fn esummary_url(pmids: &[String]) -> String {
        let ids = pmids.join(",");
        format!("{ESUMMARY_ENDPOINT}?db=pubmed&id={ids}&retmode=json")
    }

    pub fn efetch_url(pmids: &[String]) -> String {
        let ids = pmids.join(",");
        format!("{EFETCH_ENDPOINT}?db=pubmed&id={ids}&retmode=xml&rettype=abstract")
    }

    /// 从 NCBI `efetch.fcgi` XML 中提取真实完整摘要（按 PMID 映射；支持分段 Label）。
    pub fn parse_efetch_abstracts(xml: &str) -> std::collections::HashMap<String, String> {
        let mut out = std::collections::HashMap::new();
        for article in xml.split("<PubmedArticle").skip(1) {
            let block_end = article.find("</PubmedArticle>").unwrap_or(article.len());
            let Some(block) = article.get(..block_end) else {
                continue;
            };
            let pmid = block
                .find("<PMID")
                .and_then(|pos| block.get(pos..))
                .and_then(|after| {
                    let gt = after.find('>')?;
                    let body = after.get(gt + 1..)?;
                    let end = body.find("</PMID>")?;
                    let raw = body.get(..end)?.trim();
                    let digits: String = raw.chars().take_while(|c| c.is_ascii_digit()).collect();
                    if digits.is_empty() {
                        None
                    } else {
                        Some(digits)
                    }
                });
            let Some(pmid) = pmid else {
                continue;
            };

            let mut sections: Vec<String> = Vec::new();
            let mut cursor = block;
            while let Some(pos) = cursor.find("<AbstractText") {
                let Some(tag_start) = cursor.get(pos..) else {
                    break;
                };
                let Some(gt) = tag_start.find('>') else {
                    break;
                };
                let attrs = tag_start.get(..gt).unwrap_or("");
                let Some(after_gt) = tag_start.get(gt + 1..) else {
                    break;
                };
                let Some(close_pos) = after_gt.find("</AbstractText>") else {
                    cursor = after_gt;
                    continue;
                };
                let inner = after_gt.get(..close_pos).unwrap_or("");
                let cleaned = decode_xml_entities(&strip_xml_tags(inner));
                if !cleaned.is_empty() {
                    if let Some(label) = extract_xml_attr(attrs, "Label") {
                        sections.push(format!("{}: {cleaned}", label.trim()));
                    } else {
                        sections.push(cleaned);
                    }
                }
                cursor = after_gt
                    .get(close_pos + "</AbstractText>".len()..)
                    .unwrap_or("");
            }

            if !sections.is_empty() {
                out.insert(pmid, sections.join("\n"));
            }
        }
        out
    }

    pub fn parse_esearch(body: &str) -> Result<(Vec<String>, Option<usize>), String> {
        let json: serde_json::Value =
            serde_json::from_str(body).map_err(|e| format!("PubMed esearch JSON 解析失败: {e}"))?;
        let res = json
            .get("esearchresult")
            .ok_or_else(|| "PubMed esearch 响应缺少 esearchresult".to_string())?;
        let count = res["count"].as_str().and_then(|s| s.parse::<usize>().ok());
        let ids = res["idlist"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        Ok((ids, count))
    }

    pub fn parse_esummary_rows(
        body: &str,
        pmids: &[String],
    ) -> Result<Vec<serde_json::Value>, String> {
        let json: serde_json::Value = serde_json::from_str(body)
            .map_err(|e| format!("PubMed esummary JSON 解析失败: {e}"))?;
        let result = json
            .get("result")
            .ok_or_else(|| "PubMed esummary 响应缺少 result".to_string())?;
        let mut out = Vec::new();
        for pmid in pmids {
            if let Some(item) = result.get(pmid) {
                let mut obj = item.clone();
                if let Some(map) = obj.as_object_mut() {
                    map.insert("_pmid".to_string(), serde_json::Value::String(pmid.clone()));
                }
                out.push(obj);
            }
        }
        Ok(out)
    }

    pub fn summary_to_patent(item: &serde_json::Value) -> Patent {
        let pmid = item["_pmid"]
            .as_str()
            .or_else(|| item["uid"].as_str())
            .unwrap_or("")
            .trim();
        let title = item["title"]
            .as_str()
            .unwrap_or("")
            .trim()
            .trim_end_matches('.')
            .to_string();
        let journal = item["fulljournalname"]
            .as_str()
            .or_else(|| item["source"].as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let pubdate = item["pubdate"].as_str().unwrap_or("").trim().to_string();
        let year: String = pubdate.chars().take(4).collect();
        let doi = item["articleids"].as_array().and_then(|arr| {
            arr.iter().find_map(|id| {
                if id["idtype"].as_str() == Some("doi") {
                    id["value"]
                        .as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                } else {
                    None
                }
            })
        });
        let identifier = doi.clone().unwrap_or_else(|| format!("PMID:{pmid}"));
        let authors: Vec<String> = item["authors"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| a["name"].as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .take(MAX_AUTHORS)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let pubtypes: Vec<&str> = item["pubtype"]
            .as_array()
            .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();

        let mut snippet_parts = vec![format!("PubMed PMID:{pmid}")];
        if let Some(d) = doi {
            snippet_parts.push(format!("DOI:{d}"));
        }
        if !journal.is_empty() {
            snippet_parts.push(format!("期刊: {journal}"));
        }
        if !pubtypes.is_empty() {
            snippet_parts.push(format!("类型: {}", pubtypes.join("/")));
        }
        if !pubdate.is_empty() {
            snippet_parts.push(format!("发表: {pubdate}"));
        }
        let real_abstract = item["_abstract"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let abstract_text = match real_abstract {
            Some(abs) => format!("{abs}\n\n{}", snippet_parts.join(" · ")),
            None => snippet_parts.join(" · "),
        };

        Patent {
            id: uuid::Uuid::new_v4().to_string(),
            patent_number: identifier,
            title,
            abstract_text,
            description: String::new(),
            claims: String::new(),
            applicant: journal,
            inventor: authors.join(", "),
            filing_date: year,
            publication_date: pubdate,
            grant_date: None,
            ipc_codes: String::new(),
            cpc_codes: String::new(),
            priority_date: String::new(),
            country: String::new(),
            kind_code: "PUBMED".to_string(),
            family_id: None,
            legal_status: "Peer-Reviewed (PubMed)".to_string(),
            citations: "[]".into(),
            cited_by: "[]".into(),
            source: SOURCE_LABEL.into(),
            raw_json: item.to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            images: "[]".into(),
            pdf_url: format!("https://pubmed.ncbi.nlm.nih.gov/{pmid}/"),
        }
    }

    fn outcome_patents_with_db(
        db: &Database,
        query: &SearchQuery,
        rows: Vec<serde_json::Value>,
    ) -> Vec<PatentSummary> {
        let cn_query = matches!(query.language, Some(Lang::Chinese));
        let mut patents = crate::search::relevance::rank_and_gate_hits_with_options(
            db,
            SOURCE_LABEL,
            query.keyword.trim(),
            cn_query,
            None,
            true,
            &rows,
            Self::summary_to_patent,
        );
        if query.limit > 0 && patents.len() > query.limit {
            patents.truncate(query.limit);
        }
        patents
    }
}

impl SearchProvider for PubMedProvider {
    fn kind(&self) -> SourceKind {
        SourceKind::PubMed
    }

    fn search<'a>(
        &'a self,
        query: SearchQuery,
    ) -> Pin<Box<dyn Future<Output = SearchOutcome> + Send + 'a>> {
        Box::pin(async move {
            let started = std::time::Instant::now();
            let search_url = Self::esearch_url(&query);
            println!(
                "[ONLINE] {SOURCE_LABEL} url={}",
                report_excerpt(&search_url)
            );

            let (pmids, upstream_total) = match self.transport.fetch(search_url).await {
                Ok(reply) if reply.status == 200 => match Self::parse_esearch(&reply.body) {
                    Ok(v) => v,
                    Err(e) => {
                        return SearchOutcome {
                            results: Vec::new(),
                            attempts: vec![AttemptReport {
                                source: SourceKind::PubMed,
                                status: AttemptStatus::Failed(FailKind::Parse),
                                latency_ms: started.elapsed().as_millis() as u64,
                                hits: 0,
                                error: Some(e),
                                hint: None,
                            }],
                            upstream_total: None,
                        };
                    }
                },
                Ok(reply) => {
                    return SearchOutcome {
                        results: Vec::new(),
                        attempts: vec![AttemptReport {
                            source: SourceKind::PubMed,
                            status: AttemptStatus::Failed(FailKind::for_http_status(reply.status)),
                            latency_ms: started.elapsed().as_millis() as u64,
                            hits: 0,
                            error: Some(format!("PubMed esearch HTTP {}", reply.status)),
                            hint: None,
                        }],
                        upstream_total: None,
                    };
                }
                Err(PubMedFault::Network(e)) => {
                    return SearchOutcome {
                        results: Vec::new(),
                        attempts: vec![AttemptReport {
                            source: SourceKind::PubMed,
                            status: AttemptStatus::Failed(FailKind::Network),
                            latency_ms: started.elapsed().as_millis() as u64,
                            hits: 0,
                            error: Some(format!("PubMed 网络失败: {}", report_excerpt(&e))),
                            hint: None,
                        }],
                        upstream_total: None,
                    };
                }
            };

            if pmids.is_empty() {
                return SearchOutcome {
                    results: Vec::new(),
                    attempts: vec![AttemptReport {
                        source: SourceKind::PubMed,
                        status: AttemptStatus::Success,
                        latency_ms: started.elapsed().as_millis() as u64,
                        hits: 0,
                        error: None,
                        hint: None,
                    }],
                    upstream_total,
                };
            }

            let summary_url = Self::esummary_url(&pmids);
            let (mut rows, status, error_note) = match self.transport.fetch(summary_url).await {
                Ok(reply) if reply.status == 200 => {
                    match Self::parse_esummary_rows(&reply.body, &pmids) {
                        Ok(rows) => (rows, AttemptStatus::Success, None),
                        Err(e) => (Vec::new(), AttemptStatus::Failed(FailKind::Parse), Some(e)),
                    }
                }
                Ok(reply) => (
                    Vec::new(),
                    AttemptStatus::Failed(FailKind::for_http_status(reply.status)),
                    Some(format!("PubMed esummary HTTP {}", reply.status)),
                ),
                Err(PubMedFault::Network(e)) => (
                    Vec::new(),
                    AttemptStatus::Failed(FailKind::Network),
                    Some(format!("PubMed esummary 网络失败: {}", report_excerpt(&e))),
                ),
            };

            // 第三步：拉取真实 XML 摘要（efetch 失败时静默降级保留 esummary 元数据，不丢命中）
            if matches!(status, AttemptStatus::Success) && !rows.is_empty() {
                let fetch_url = Self::efetch_url(&pmids);
                if let Ok(reply) = self.transport.fetch(fetch_url).await {
                    if reply.status == 200 {
                        let abstracts = Self::parse_efetch_abstracts(&reply.body);
                        for row in &mut rows {
                            let pmid_key = row["_pmid"]
                                .as_str()
                                .or_else(|| row["uid"].as_str())
                                .unwrap_or("")
                                .trim();
                            if let Some(abs) = abstracts.get(pmid_key) {
                                if let Some(map) = row.as_object_mut() {
                                    map.insert(
                                        "_abstract".to_string(),
                                        serde_json::Value::String(abs.clone()),
                                    );
                                }
                            }
                        }
                    }
                }
            }

            let patents = if matches!(status, AttemptStatus::Success) {
                let db = self.db.clone();
                let q = query.clone();
                tokio::task::spawn_blocking(move || Self::outcome_patents_with_db(&db, &q, rows))
                    .await
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let hits = patents.len();

            SearchOutcome {
                results: merged_from(SourceKind::PubMed, patents),
                attempts: vec![AttemptReport {
                    source: SourceKind::PubMed,
                    status,
                    latency_ms: started.elapsed().as_millis() as u64,
                    hits,
                    error: error_note,
                    hint: None,
                }],
                upstream_total,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::model::Lang;
    use crate::types::search::SearchType;
    use std::sync::Mutex;

    struct TripleStubTransport {
        esearch_body: String,
        esummary_body: String,
        efetch_reply: Result<PubMedReply, PubMedFault>,
        seen_urls: Mutex<Vec<String>>,
    }

    impl PubMedTransport for TripleStubTransport {
        fn fetch(
            &self,
            url: String,
        ) -> Pin<Box<dyn Future<Output = Result<PubMedReply, PubMedFault>> + Send + '_>> {
            if let Ok(mut seen) = self.seen_urls.lock() {
                seen.push(url.clone());
            }
            let reply = if url.contains("esearch.fcgi") {
                Ok(PubMedReply {
                    status: 200,
                    body: self.esearch_body.clone(),
                })
            } else if url.contains("esummary.fcgi") {
                Ok(PubMedReply {
                    status: 200,
                    body: self.esummary_body.clone(),
                })
            } else {
                self.efetch_reply.clone()
            };
            Box::pin(async move { reply })
        }
    }

    #[tokio::test]
    async fn pubmed_three_step_extracts_doi_journal_and_real_xml_abstract() {
        let db = Arc::new(Database::init(":memory:").unwrap());
        let esearch = r#"{"esearchresult":{"count":"128","idlist":["39001122"]}}"#;
        let esummary = r#"{
            "result": {
                "uids": ["39001122"],
                "39001122": {
                    "uid": "39001122",
                    "title": "Thermal ablation catheter cooling optimization for cardiac arrhythmia.",
                    "fulljournalname": "Journal of Biomedical Engineering",
                    "pubdate": "2025 Mar",
                    "authors": [{"name": "Li W"}, {"name": "Wang Y"}],
                    "pubtype": ["Journal Article"],
                    "articleids": [
                        {"idtype": "pubmed", "value": "39001122"},
                        {"idtype": "doi", "value": "10.1016/j.jbe.2025.100099"}
                    ]
                }
            }
        }"#;
        let efetch_xml = r#"<PubmedArticleSet>
            <PubmedArticle>
                <MedlineCitation>
                    <PMID Version="1">39001122</PMID>
                    <Article><Abstract>
                        <AbstractText Label="BACKGROUND">Saline irrigation reduces thermal injury &amp; char formation.</AbstractText>
                        <AbstractText Label="METHODS">Finite element modeling validated <i>in vitro</i>.</AbstractText>
                    </Abstract></Article>
                </MedlineCitation>
            </PubmedArticle>
        </PubmedArticleSet>"#;
        let transport = Arc::new(TripleStubTransport {
            esearch_body: esearch.into(),
            esummary_body: esummary.into(),
            efetch_reply: Ok(PubMedReply {
                status: 200,
                body: efetch_xml.into(),
            }),
            seen_urls: Mutex::new(Vec::new()),
        });
        let provider = PubMedProvider::with_transport(db, transport.clone());
        let q = SearchQuery {
            keyword: "thermal ablation catheter cooling".into(),
            country: None,
            language: Some(Lang::English),
            assignee: None,
            exact_assignee: false,
            date_from: None,
            date_to: None,
            limit: 10,
            page: 2,
            sort_by: None,
            search_type: Some(SearchType::Keyword),
        };
        let out = provider.search(q).await;
        assert_eq!(out.attempts[0].status, AttemptStatus::Success);
        assert_eq!(out.upstream_total, Some(128));
        assert_eq!(out.results.len(), 1);
        let item = &out.results[0].summary;
        assert_eq!(item.patent_number, "10.1016/j.jbe.2025.100099");
        assert_eq!(item.applicant, "Journal of Biomedical Engineering");
        assert!(item
            .abstract_text
            .contains("BACKGROUND: Saline irrigation reduces thermal injury & char formation."));
        assert!(item
            .abstract_text
            .contains("METHODS: Finite element modeling validated in vitro."));
        assert!(item.abstract_text.contains("PMID:39001122"));

        let seen = transport.seen_urls.lock().unwrap();
        assert!(seen.iter().any(|u| u.contains("retstart=10")));
        assert!(seen.iter().any(|u| u.contains("efetch.fcgi")));
    }

    #[tokio::test]
    async fn pubmed_falls_back_gracefully_when_efetch_fails() {
        let db = Arc::new(Database::init(":memory:").unwrap());
        let esearch = r#"{"esearchresult":{"count":"1","idlist":["39001122"]}}"#;
        let esummary = r#"{
            "result": {
                "uids": ["39001122"],
                "39001122": {
                    "uid": "39001122",
                    "title": "Thermal ablation catheter cooling study.",
                    "fulljournalname": "Med Eng",
                    "pubdate": "2025",
                    "articleids": [{"idtype": "pubmed", "value": "39001122"}]
                }
            }
        }"#;
        let provider = PubMedProvider::with_transport(
            db,
            Arc::new(TripleStubTransport {
                esearch_body: esearch.into(),
                esummary_body: esummary.into(),
                efetch_reply: Err(PubMedFault::Network("timeout".into())),
                seen_urls: Mutex::new(Vec::new()),
            }),
        );
        let q = SearchQuery {
            keyword: "thermal ablation catheter".into(),
            country: None,
            language: Some(Lang::English),
            assignee: None,
            exact_assignee: false,
            date_from: None,
            date_to: None,
            limit: 10,
            page: 1,
            sort_by: None,
            search_type: Some(SearchType::Keyword),
        };
        let out = provider.search(q).await;
        assert_eq!(out.attempts[0].status, AttemptStatus::Success);
        assert_eq!(out.results.len(), 1);
        assert!(out.results[0]
            .summary
            .abstract_text
            .contains("PMID:39001122"));
    }
}
