//! 模块职责：arXiv 预印本检索源（v0.9.101，免费无 Key Atom API）。
//! 上游调用者：`src/routes/search.rs`（`online_chain_providers` / `api_search_omni` / `/api/search/source`）与 `src/pipeline/steps/search.rs`。
//! 模块专属禁区：严禁编造 arXiv ID 或摘要；必须显式设 `connect_timeout` + `timeout`，禁 `unwrap()`/`expect()` 与裸字节切片。

use crate::db::Database;
use crate::patent::Patent;
use crate::search::merge::merged_from;
use crate::search::model::{
    report_excerpt, AttemptReport, AttemptStatus, FailKind, Lang, SearchOutcome, SearchQuery,
    SourceKind,
};
use crate::search::provider::SearchProvider;
use crate::search::providers::pubmed::{decode_xml_entities, extract_xml_attr, strip_xml_tags};
use crate::types::search::PatentSummary;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

const API_ENDPOINT: &str = "https://export.arxiv.org/api/query";
const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(15);
const SOURCE_LABEL: &str = "arxiv";
const MAX_AUTHORS: usize = 5;
pub const PER_PAGE: usize = 10;

#[derive(Debug, Clone)]
pub struct ArxivReply {
    pub status: u16,
    pub body: String,
}

#[derive(Debug, Clone)]
pub enum ArxivFault {
    Network(String),
}

pub trait ArxivTransport: Send + Sync {
    fn fetch(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<ArxivReply, ArxivFault>> + Send + '_>>;
}

pub struct ReqwestArxivTransport {
    client: Result<reqwest::Client, String>,
}

impl ReqwestArxivTransport {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(UPSTREAM_TIMEOUT)
            .user_agent("InnoForge/0.9.101 (Preprint Academic Search)")
            .build()
            .map_err(|e| format!("arXiv HTTP 客户端初始化失败: {e}"));
        Self { client }
    }
}

impl Default for ReqwestArxivTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl ArxivTransport for ReqwestArxivTransport {
    fn fetch(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<ArxivReply, ArxivFault>> + Send + '_>> {
        Box::pin(async move {
            let client = self
                .client
                .as_ref()
                .map_err(|e| ArxivFault::Network(e.clone()))?;
            match client.get(&url).send().await {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let body = resp.text().await.unwrap_or_default();
                    Ok(ArxivReply { status, body })
                }
                Err(e) => Err(ArxivFault::Network(e.to_string())),
            }
        })
    }
}

pub struct ArxivProvider {
    db: Arc<Database>,
    transport: Arc<dyn ArxivTransport>,
}

impl ArxivProvider {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            db,
            transport: Arc::new(ReqwestArxivTransport::new()),
        }
    }

    pub fn with_transport(db: Arc<Database>, transport: Arc<dyn ArxivTransport>) -> Self {
        Self { db, transport }
    }

    pub fn request_url(query: &SearchQuery) -> String {
        let raw_q = format!("all:{}", query.keyword.trim());
        let q = urlencoding::encode(&raw_q);
        let start = query.page.saturating_sub(1) * PER_PAGE;
        format!("{API_ENDPOINT}?search_query={q}&start={start}&max_results={PER_PAGE}")
    }

    fn tag_text(block: &str, tag: &str) -> Option<String> {
        let open = format!("<{tag}");
        let close = format!("</{tag}>");
        let pos = block.find(&open)?;
        let after_open = block.get(pos + open.len()..)?;
        let gt = after_open.find('>')?;
        let inner_and_rest = after_open.get(gt + 1..)?;
        let end = inner_and_rest.find(&close)?;
        let inner = inner_and_rest.get(..end)?;
        let cleaned = decode_xml_entities(&strip_xml_tags(inner));
        if cleaned.is_empty() {
            None
        } else {
            Some(cleaned)
        }
    }

    /// 解析 arXiv Atom XML 响应，返回 `(条目列表, opensearch:totalResults)`。
    pub fn parse_feed(xml: &str) -> Result<(Vec<Patent>, Option<usize>), String> {
        if !xml.contains("<feed") {
            return Err("arXiv 响应不是有效 Atom XML（缺少 <feed>）".to_string());
        }
        let total = Self::tag_text(xml, "opensearch:totalResults")
            .and_then(|s| s.trim().parse::<usize>().ok());
        let mut out = Vec::new();
        for entry_raw in xml.split("<entry>").skip(1) {
            let end = entry_raw.find("</entry>").unwrap_or(entry_raw.len());
            let Some(block) = entry_raw.get(..end) else {
                continue;
            };
            let raw_id = Self::tag_text(block, "id").unwrap_or_default();
            let canonical_id = crate::types::patent::canonical_patent_key(&raw_id);
            let identifier = if canonical_id.starts_with("ARXIV:") {
                canonical_id
            } else {
                raw_id.clone()
            };
            let title = Self::tag_text(block, "title").unwrap_or_default();
            let summary = Self::tag_text(block, "summary").unwrap_or_default();
            let published = Self::tag_text(block, "published").unwrap_or_default();
            let pub_date: String = published.chars().take(10).collect();
            let year: String = published.chars().take(4).collect();

            let mut authors = Vec::new();
            for author_chunk in block.split("<author>").skip(1) {
                let a_end = author_chunk.find("</author>").unwrap_or(author_chunk.len());
                if let Some(a_block) = author_chunk.get(..a_end) {
                    if let Some(name) = Self::tag_text(a_block, "name") {
                        authors.push(name);
                    }
                }
                if authors.len() >= MAX_AUTHORS {
                    break;
                }
            }

            let mut pdf_url = String::new();
            for link_seg in block.split("<link ").skip(1) {
                let tag_end = link_seg.find('>').unwrap_or(link_seg.len());
                if let Some(attrs) = link_seg.get(..tag_end) {
                    let title_attr = extract_xml_attr(attrs, "title").unwrap_or_default();
                    let type_attr = extract_xml_attr(attrs, "type").unwrap_or_default();
                    if title_attr.eq_ignore_ascii_case("pdf")
                        || type_attr.eq_ignore_ascii_case("application/pdf")
                    {
                        if let Some(href) = extract_xml_attr(attrs, "href") {
                            pdf_url = href;
                            break;
                        }
                    }
                }
            }
            if pdf_url.is_empty() {
                if let Some(core) = identifier.strip_prefix("ARXIV:") {
                    pdf_url = format!("https://arxiv.org/pdf/{core}.pdf");
                }
            }

            let primary_cat = block
                .find("<arxiv:primary_category")
                .and_then(|pos| block.get(pos..))
                .and_then(|seg| seg.get(..seg.find('>')?))
                .and_then(|attrs| extract_xml_attr(attrs, "term"))
                .or_else(|| {
                    block
                        .find("<category ")
                        .and_then(|pos| block.get(pos..))
                        .and_then(|seg| seg.get(..seg.find('>')?))
                        .and_then(|attrs| extract_xml_attr(attrs, "term"))
                })
                .unwrap_or_default();

            if title.is_empty() && identifier.is_empty() {
                continue;
            }

            let applicant = if primary_cat.is_empty() {
                "arXiv".to_string()
            } else {
                format!("arXiv ({primary_cat})")
            };

            out.push(Patent {
                id: uuid::Uuid::new_v4().to_string(),
                patent_number: identifier,
                title,
                abstract_text: summary,
                description: String::new(),
                claims: String::new(),
                applicant,
                inventor: authors.join(", "),
                filing_date: year,
                publication_date: pub_date,
                grant_date: None,
                ipc_codes: String::new(),
                cpc_codes: String::new(),
                priority_date: String::new(),
                country: String::new(),
                kind_code: "ARXIV".to_string(),
                family_id: None,
                legal_status: "Preprint (arXiv)".to_string(),
                citations: "[]".into(),
                cited_by: "[]".into(),
                source: SOURCE_LABEL.into(),
                raw_json: serde_json::json!({
                    "id": raw_id,
                    "primary_category": primary_cat,
                    "pdf_url": pdf_url,
                })
                .to_string(),
                created_at: chrono::Utc::now().to_rfc3339(),
                images: "[]".into(),
                pdf_url,
            });
        }
        Ok((out, total))
    }

    fn outcome_patents_with_db(
        db: &Database,
        query: &SearchQuery,
        rows: Vec<Patent>,
    ) -> Vec<PatentSummary> {
        let cn_query = matches!(query.language, Some(Lang::Chinese));
        let values: Vec<serde_json::Value> = rows
            .into_iter()
            .filter_map(|p| serde_json::to_value(p).ok())
            .collect();
        let mut patents = crate::search::relevance::rank_and_gate_hits_with_options(
            db,
            SOURCE_LABEL,
            query.keyword.trim(),
            cn_query,
            None,
            true,
            &values,
            |v| serde_json::from_value::<Patent>(v.clone()).unwrap_or_default(),
        );
        if query.limit > 0 && patents.len() > query.limit {
            patents.truncate(query.limit);
        }
        patents
    }
}

impl SearchProvider for ArxivProvider {
    fn kind(&self) -> SourceKind {
        SourceKind::Arxiv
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
                Ok(reply) if reply.status == 200 => match Self::parse_feed(&reply.body) {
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
                            "arXiv HTTP {} ({})",
                            reply.status,
                            report_excerpt(&reply.body)
                        )),
                    )
                }
                Err(ArxivFault::Network(e)) => (
                    Vec::new(),
                    None,
                    AttemptStatus::Failed(FailKind::Network),
                    Some(format!("arXiv 网络失败: {}", report_excerpt(&e))),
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
                results: merged_from(SourceKind::Arxiv, patents),
                attempts: vec![AttemptReport {
                    source: SourceKind::Arxiv,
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
        reply: Result<ArxivReply, ArxivFault>,
        seen: Mutex<Vec<String>>,
    }

    impl ArxivTransport for StubTransport {
        fn fetch(
            &self,
            url: String,
        ) -> Pin<Box<dyn Future<Output = Result<ArxivReply, ArxivFault>> + Send + '_>> {
            if let Ok(mut s) = self.seen.lock() {
                s.push(url);
            }
            let r = self.reply.clone();
            Box::pin(async move { r })
        }
    }

    #[tokio::test]
    async fn arxiv_parses_atom_entries_normalizes_id_pdf_and_pages() {
        let db = Arc::new(Database::init(":memory:").unwrap());
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <feed xmlns="http://www.w3.org/2005/Atom" xmlns:opensearch="http://a9.com/-/spec/opensearch/1.1/" xmlns:arxiv="http://arxiv.org/schemas/atom">
            <opensearch:totalResults>95</opensearch:totalResults>
            <entry>
                <id>http://arxiv.org/abs/2501.99001v2</id>
                <published>2025-01-12T08:00:00Z</published>
                <title>Liquid Cooling Channels for Solid State Battery Packs</title>
                <summary>We demonstrate a low-resistance liquid cooling channel architecture &amp; thermal model.</summary>
                <author><name>Alice Wu</name></author>
                <author><name>Bob Lin</name></author>
                <link title="pdf" href="https://arxiv.org/pdf/2501.99001v2" rel="related" type="application/pdf"/>
                <arxiv:primary_category term="physics.app-ph"/>
            </entry>
        </feed>"#;
        let transport = Arc::new(StubTransport {
            reply: Ok(ArxivReply {
                status: 200,
                body: xml.into(),
            }),
            seen: Mutex::new(Vec::new()),
        });
        let provider = ArxivProvider::with_transport(db.clone(), transport.clone());
        let q = SearchQuery {
            keyword: "liquid cooling solid state battery".into(),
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
        assert_eq!(out.upstream_total, Some(95));
        assert_eq!(out.results.len(), 1);
        let item = &out.results[0].summary;
        assert_eq!(item.patent_number, "ARXIV:2501.99001");
        assert_eq!(item.applicant, "arXiv (physics.app-ph)");
        assert!(item
            .abstract_text
            .contains("low-resistance liquid cooling channel architecture & thermal model."));
        let saved = db
            .find_patent_by_number("arXiv:2501.99001v2")
            .unwrap()
            .expect("arxiv paper saved in db");
        assert_eq!(saved.pdf_url, "https://arxiv.org/pdf/2501.99001v2");
        assert!(transport.seen.lock().unwrap()[0].contains("start=10"));
    }

    #[tokio::test]
    async fn arxiv_malformed_xml_reports_parse_and_503_reports_quota() {
        let db = Arc::new(Database::init(":memory:").unwrap());
        let q = SearchQuery {
            keyword: "battery".into(),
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
        let bad = ArxivProvider::with_transport(
            db.clone(),
            Arc::new(StubTransport {
                reply: Ok(ArxivReply {
                    status: 200,
                    body: "not xml".into(),
                }),
                seen: Mutex::new(Vec::new()),
            }),
        );
        assert_eq!(
            bad.search(q.clone()).await.attempts[0].status,
            AttemptStatus::Failed(FailKind::Parse)
        );
        let q429 = ArxivProvider::with_transport(
            db.clone(),
            Arc::new(StubTransport {
                reply: Ok(ArxivReply {
                    status: 429,
                    body: "rate limited".into(),
                }),
                seen: Mutex::new(Vec::new()),
            }),
        );
        assert_eq!(
            q429.search(q.clone()).await.attempts[0].status,
            AttemptStatus::Failed(FailKind::Quota)
        );
        let q503 = ArxivProvider::with_transport(
            db,
            Arc::new(StubTransport {
                reply: Ok(ArxivReply {
                    status: 503,
                    body: "busy".into(),
                }),
                seen: Mutex::new(Vec::new()),
            }),
        );
        assert_eq!(
            q503.search(q).await.attempts[0].status,
            AttemptStatus::Failed(FailKind::Network)
        );
    }
}
