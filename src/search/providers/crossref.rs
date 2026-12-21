//! 模块职责：Crossref 权威 DOI 元数据检索源（v0.9.101，免费无 Key REST API）。
//! 上游调用者：`src/routes/search.rs`（`online_chain_providers` / `api_search_omni` / `/api/search/source`）与 `src/pipeline/steps/search.rs`。
//! 模块专属禁区：严禁编造 DOI/卷期/出版商；必须显式设 `connect_timeout` + `timeout`，禁 `unwrap()`/`expect()` 与裸字节切片。

use crate::db::Database;
use crate::patent::Patent;
use crate::search::merge::merged_from;
use crate::search::model::{
    report_excerpt, AttemptReport, AttemptStatus, FailKind, Lang, SearchOutcome, SearchQuery,
    SourceKind,
};
use crate::search::provider::SearchProvider;
use crate::search::providers::pubmed::{decode_xml_entities, strip_xml_tags};
use crate::types::search::PatentSummary;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

const API_ENDPOINT: &str = "https://api.crossref.org/works";
const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(15);
const SOURCE_LABEL: &str = "crossref";
const MAX_AUTHORS: usize = 5;
pub const PER_PAGE: usize = 10;

#[derive(Debug, Clone)]
pub struct CrossrefReply {
    pub status: u16,
    pub body: String,
}

#[derive(Debug, Clone)]
pub enum CrossrefFault {
    Network(String),
}

pub trait CrossrefTransport: Send + Sync {
    fn fetch(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<CrossrefReply, CrossrefFault>> + Send + '_>>;
}

pub struct ReqwestCrossrefTransport {
    client: Result<reqwest::Client, String>,
}

impl ReqwestCrossrefTransport {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(UPSTREAM_TIMEOUT)
            .user_agent("InnoForge/0.9.101 (Academic Metadata Search)")
            .build()
            .map_err(|e| format!("Crossref HTTP 客户端初始化失败: {e}"));
        Self { client }
    }
}

impl Default for ReqwestCrossrefTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl CrossrefTransport for ReqwestCrossrefTransport {
    fn fetch(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<CrossrefReply, CrossrefFault>> + Send + '_>> {
        Box::pin(async move {
            let client = self
                .client
                .as_ref()
                .map_err(|e| CrossrefFault::Network(e.clone()))?;
            match client.get(&url).send().await {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let body = resp.text().await.unwrap_or_default();
                    Ok(CrossrefReply { status, body })
                }
                Err(e) => Err(CrossrefFault::Network(e.to_string())),
            }
        })
    }
}

pub struct CrossrefProvider {
    db: Arc<Database>,
    transport: Arc<dyn CrossrefTransport>,
}

impl CrossrefProvider {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            db,
            transport: Arc::new(ReqwestCrossrefTransport::new()),
        }
    }

    pub fn with_transport(db: Arc<Database>, transport: Arc<dyn CrossrefTransport>) -> Self {
        Self { db, transport }
    }

    pub fn request_url(query: &SearchQuery) -> String {
        let q = urlencoding::encode(query.keyword.trim());
        let offset = query.page.saturating_sub(1) * PER_PAGE;
        if offset > 0 {
            format!("{API_ENDPOINT}?query={q}&rows={PER_PAGE}&offset={offset}")
        } else {
            format!("{API_ENDPOINT}?query={q}&rows={PER_PAGE}")
        }
    }

    pub fn parse_rows(body: &str) -> Result<(Vec<serde_json::Value>, Option<usize>), String> {
        let json: serde_json::Value =
            serde_json::from_str(body).map_err(|e| format!("Crossref JSON 解析失败: {e}"))?;
        let msg = json
            .get("message")
            .ok_or_else(|| "Crossref 响应缺少 message 对象".to_string())?;
        let total = msg
            .get("total-results")
            .and_then(|v| v.as_u64())
            .map(|n| n as usize);
        let items = msg
            .get("items")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        Ok((items, total))
    }

    fn extract_date(item: &serde_json::Value) -> (String, String) {
        for key in ["published-print", "published-online", "issued", "created"] {
            if let Some(parts) = item[key]["date-parts"]
                .as_array()
                .and_then(|outer| outer.first())
                .and_then(|inner| inner.as_array())
            {
                let nums: Vec<i64> = parts.iter().filter_map(|v| v.as_i64()).collect();
                if let Some(&y) = nums.first() {
                    let full = match (nums.get(1), nums.get(2)) {
                        (Some(&m), Some(&d)) => format!("{y:04}-{m:02}-{d:02}"),
                        (Some(&m), None) => format!("{y:04}-{m:02}"),
                        _ => format!("{y:04}"),
                    };
                    return (format!("{y:04}"), full);
                }
            }
        }
        (String::new(), String::new())
    }

    pub fn item_to_patent(item: &serde_json::Value) -> Patent {
        let doi = item["DOI"].as_str().unwrap_or("").trim().to_string();
        let raw_title = item["title"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let title = decode_xml_entities(&strip_xml_tags(raw_title));

        let journal = item["container-title"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let publisher = item["publisher"].as_str().unwrap_or("").trim().to_string();
        let volume = item["volume"].as_str().unwrap_or("").trim();
        let issue = item["issue"].as_str().unwrap_or("").trim();
        let page = item["page"].as_str().unwrap_or("").trim();

        let (year, pub_date) = Self::extract_date(item);

        let authors: Vec<String> = item["author"]
            .as_array()
            .map(|list| {
                list.iter()
                    .filter_map(|a| {
                        let given = a["given"].as_str().unwrap_or("").trim();
                        let family = a["family"].as_str().unwrap_or("").trim();
                        let name = match (given.is_empty(), family.is_empty()) {
                            (false, false) => format!("{given} {family}"),
                            (true, false) => family.to_string(),
                            (false, true) => given.to_string(),
                            (true, true) => a["name"].as_str().unwrap_or("").trim().to_string(),
                        };
                        if name.is_empty() {
                            None
                        } else {
                            Some(name)
                        }
                    })
                    .take(MAX_AUTHORS)
                    .collect()
            })
            .unwrap_or_default();

        let mut cite_parts = Vec::new();
        if !doi.is_empty() {
            cite_parts.push(format!("DOI:{doi}"));
        }
        if !journal.is_empty() {
            cite_parts.push(journal.clone());
        }
        if !volume.is_empty() {
            let vol = if !issue.is_empty() {
                format!("Vol.{volume}({issue})")
            } else {
                format!("Vol.{volume}")
            };
            cite_parts.push(vol);
        }
        if !page.is_empty() {
            cite_parts.push(format!("pp.{page}"));
        }
        if !publisher.is_empty() {
            cite_parts.push(publisher.clone());
        }

        let cleaned_abs = item["abstract"]
            .as_str()
            .map(|s| decode_xml_entities(&strip_xml_tags(s)))
            .filter(|s| !s.is_empty());
        let abstract_text = match cleaned_abs {
            Some(abs) if !cite_parts.is_empty() => format!("{abs}\n\n{}", cite_parts.join(" · ")),
            Some(abs) => abs,
            None => cite_parts.join(" · "),
        };

        let pdf_url = item["link"]
            .as_array()
            .and_then(|arr| {
                arr.iter().find_map(|l| {
                    let ct = l["content-type"].as_str().unwrap_or("");
                    if ct.contains("pdf") {
                        l["URL"]
                            .as_str()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(str::to_string)
                    } else {
                        None
                    }
                })
            })
            .or_else(|| {
                item["resource"]["primary"]["URL"]
                    .as_str()
                    .or_else(|| item["URL"].as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .unwrap_or_default();

        let legal_status = if cite_parts.is_empty() {
            "CrossRef".to_string()
        } else {
            format!("CrossRef|{}", cite_parts.join(" · "))
        };

        Patent {
            id: uuid::Uuid::new_v4().to_string(),
            patent_number: doi,
            title,
            abstract_text,
            description: String::new(),
            claims: String::new(),
            applicant: if journal.is_empty() {
                publisher
            } else {
                journal
            },
            inventor: authors.join(", "),
            filing_date: year,
            publication_date: pub_date,
            grant_date: None,
            ipc_codes: String::new(),
            cpc_codes: String::new(),
            priority_date: String::new(),
            country: String::new(),
            kind_code: "CROSSREF".to_string(),
            family_id: None,
            legal_status,
            citations: "[]".into(),
            cited_by: "[]".into(),
            source: SOURCE_LABEL.into(),
            raw_json: item.to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            images: "[]".into(),
            pdf_url,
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
            Self::item_to_patent,
        );
        if query.limit > 0 && patents.len() > query.limit {
            patents.truncate(query.limit);
        }
        patents
    }
}

impl SearchProvider for CrossrefProvider {
    fn kind(&self) -> SourceKind {
        SourceKind::Crossref
    }

    fn search<'a>(
        &'a self,
        query: SearchQuery,
    ) -> Pin<Box<dyn Future<Output = SearchOutcome> + Send + 'a>> {
        Box::pin(async move {
            let started = std::time::Instant::now();
            let url = Self::request_url(&query);
            println!("[ONLINE] {SOURCE_LABEL} url={}", report_excerpt(&url));

            let (rows, upstream_total, status, error_note) = match self.transport.fetch(url).await {
                Ok(reply) if reply.status == 200 => match Self::parse_rows(&reply.body) {
                    Ok((rows, total)) => (rows, total, AttemptStatus::Success, None),
                    Err(e) => (
                        Vec::new(),
                        None,
                        AttemptStatus::Failed(FailKind::Parse),
                        Some(e),
                    ),
                },
                Ok(reply) => {
                    let fk = FailKind::for_http_status(reply.status);
                    (
                        Vec::new(),
                        None,
                        AttemptStatus::Failed(fk),
                        Some(format!(
                            "Crossref HTTP {} ({})",
                            reply.status,
                            report_excerpt(&reply.body)
                        )),
                    )
                }
                Err(CrossrefFault::Network(e)) => (
                    Vec::new(),
                    None,
                    AttemptStatus::Failed(FailKind::Network),
                    Some(format!("Crossref 网络失败: {}", report_excerpt(&e))),
                ),
            };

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
                results: merged_from(SourceKind::Crossref, patents),
                attempts: vec![AttemptReport {
                    source: SourceKind::Crossref,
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

    struct StubTransport {
        reply: Result<CrossrefReply, CrossrefFault>,
        seen: Mutex<Vec<String>>,
    }

    impl CrossrefTransport for StubTransport {
        fn fetch(
            &self,
            url: String,
        ) -> Pin<Box<dyn Future<Output = Result<CrossrefReply, CrossrefFault>> + Send + '_>>
        {
            if let Ok(mut s) = self.seen.lock() {
                s.push(url);
            }
            let r = self.reply.clone();
            Box::pin(async move { r })
        }
    }

    #[tokio::test]
    async fn crossref_parses_jats_abstract_metadata_pdf_and_offset() {
        let db = Arc::new(Database::init(":memory:").unwrap());
        let body = r#"{
            "message": {
                "total-results": 250,
                "items": [{
                    "DOI": "10.1234/innoforge.synth.001",
                    "title": ["Microfluidic Valve Array for Thermal Management"],
                    "abstract": "<jats:p>A compact microfluidic valve reduces pump power &amp; pressure drop.</jats:p>",
                    "container-title": ["Journal of Microfluidics"],
                    "publisher": "Synth Press",
                    "volume": "12",
                    "issue": "3",
                    "page": "101-112",
                    "published-print": {"date-parts": [[2025, 6, 15]]},
                    "author": [{"given": "Wei", "family": "Zhang"}, {"given": "Lin", "family": "Chen"}],
                    "link": [{"URL": "https://example.org/paper.pdf", "content-type": "application/pdf"}]
                }]
            }
        }"#;
        let transport = Arc::new(StubTransport {
            reply: Ok(CrossrefReply {
                status: 200,
                body: body.into(),
            }),
            seen: Mutex::new(Vec::new()),
        });
        let provider = CrossrefProvider::with_transport(db.clone(), transport.clone());
        let q = SearchQuery {
            keyword: "microfluidic valve thermal management".into(),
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
        assert_eq!(out.upstream_total, Some(250));
        assert_eq!(out.results.len(), 1);
        let item = &out.results[0].summary;
        assert_eq!(item.patent_number, "10.1234/innoforge.synth.001");
        assert_eq!(item.applicant, "Journal of Microfluidics");
        assert!(item
            .abstract_text
            .contains("A compact microfluidic valve reduces pump power & pressure drop."));
        assert!(item.abstract_text.contains("Vol.12(3)"));
        assert!(item.abstract_text.contains("pp.101-112"));
        assert!(item.abstract_text.contains("Synth Press"));
        let saved = db
            .find_patent_by_number("10.1234/innoforge.synth.001")
            .unwrap()
            .expect("crossref record saved in db");
        assert_eq!(saved.pdf_url, "https://example.org/paper.pdf");
        assert!(transport.seen.lock().unwrap()[0].contains("offset=10"));
    }

    #[tokio::test]
    async fn crossref_http_429_and_bad_json_classified() {
        let db = Arc::new(Database::init(":memory:").unwrap());
        let q = SearchQuery {
            keyword: "battery cooling".into(),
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
        let p429 = CrossrefProvider::with_transport(
            db.clone(),
            Arc::new(StubTransport {
                reply: Ok(CrossrefReply {
                    status: 429,
                    body: "rate limited".into(),
                }),
                seen: Mutex::new(Vec::new()),
            }),
        );
        assert_eq!(
            p429.search(q.clone()).await.attempts[0].status,
            AttemptStatus::Failed(FailKind::Quota)
        );
        let pbad = CrossrefProvider::with_transport(
            db,
            Arc::new(StubTransport {
                reply: Ok(CrossrefReply {
                    status: 200,
                    body: "<html>oops</html>".into(),
                }),
                seen: Mutex::new(Vec::new()),
            }),
        );
        assert_eq!(
            pbad.search(q).await.attempts[0].status,
            AttemptStatus::Failed(FailKind::Parse)
        );
    }
}
