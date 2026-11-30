use super::{html_escape, AppState};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

fn no_cache_headers() -> [(String, String); 3] {
    [
        (
            "Cache-Control".to_string(),
            "no-cache, no-store, must-revalidate".to_string(),
        ),
        ("Pragma".to_string(), "no-cache".to_string()),
        ("Expires".to_string(), "0".to_string()),
    ]
}

pub async fn index_page() -> Response {
    let html = include_str!("../../templates/index.html")
        .replace("{{version}}", env!("CARGO_PKG_VERSION"));
    (no_cache_headers(), Html(html)).into_response()
}

pub async fn search_page() -> Response {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let html = include_str!("../../templates/search.html")
        .replace("{{timestamp}}", &timestamp.to_string());
    (no_cache_headers(), Html(html)).into_response()
}

pub async fn ai_page() -> Response {
    (
        no_cache_headers(),
        Html(include_str!("../../templates/ai.html").to_string()),
    )
        .into_response()
}

pub async fn compare_page() -> Response {
    (
        no_cache_headers(),
        Html(include_str!("../../templates/compare.html").to_string()),
    )
        .into_response()
}

pub async fn idea_page() -> Response {
    (
        no_cache_headers(),
        Html(include_str!("../../templates/idea.html").to_string()),
    )
        .into_response()
}

pub async fn settings_page() -> Response {
    (
        no_cache_headers(),
        Html(include_str!("../../templates/settings.html").to_string()),
    )
        .into_response()
}

pub async fn office_action_response_page() -> Response {
    let html = include_str!("../../templates/office_action_response.html").to_string();
    let headers = [("Cache-Control", "no-cache, no-store, must-revalidate")];
    (headers, Html(html)).into_response()
}

fn safe_images_json(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "[]".to_string();
    }
    match serde_json::from_str::<serde_json::Value>(trimmed) {
        Ok(serde_json::Value::Array(_)) => serde_json::to_string(&trimmed)
            .ok()
            .and_then(|_| {
                serde_json::from_str::<serde_json::Value>(trimmed)
                    .ok()
                    .and_then(|v| serde_json::to_string(&v).ok())
            })
            .map(|s| {
                s.replace("</", "<\\/")
                    .replace('\u{2028}', "\\u2028")
                    .replace('\u{2029}', "\\u2029")
            })
            .unwrap_or_else(|| "[]".to_string()),
        _ => "[]".to_string(),
    }
}

fn html_and_js_inline_escape(raw: &str) -> String {
    html_escape(raw)
        .replace(['\r', '\n', '\u{2028}', '\u{2029}'], " ")
        .replace('\\', "&#92;")
}

pub async fn patent_detail_page(Path(id): Path<String>, State(s): State<AppState>) -> Response {
    let t = include_str!("../../templates/patent_detail.html");
    let db = s.db.clone();
    let lookup_id = id.clone();
    let patent_opt = tokio::task::spawn_blocking(move || db.get_patent(&lookup_id))
        .await
        .ok()
        .and_then(|r| r.ok())
        .flatten();

    match patent_opt {
        Some(p) => {
            let inline_pn = html_and_js_inline_escape(&p.patent_number);
            let inline_grant = html_and_js_inline_escape(&p.grant_date.unwrap_or_default());
            let inline_legal = html_and_js_inline_escape(
                &crate::routes::patent::dedup_legal_status_summary(&p.legal_status),
            );
            let inline_id = html_and_js_inline_escape(&p.id);
            let inline_pdf = html_and_js_inline_escape(&p.pdf_url);
            let images_json = safe_images_json(&p.images);

            Html(
                t.replace("{{patent_number}}", &inline_pn)
                    .replace("{{title}}", &html_escape(&p.title))
                    .replace("{{abstract_text}}", &html_escape(&p.abstract_text))
                    .replace("{{description}}", &html_escape(&p.description))
                    .replace("{{claims}}", &html_escape(&p.claims))
                    .replace("{{applicant}}", &html_escape(&p.applicant))
                    .replace("{{inventor}}", &html_escape(&p.inventor))
                    .replace("{{filing_date}}", &html_escape(&p.filing_date))
                    .replace("{{publication_date}}", &html_escape(&p.publication_date))
                    .replace("{{grant_date}}", &inline_grant)
                    .replace("{{ipc_codes}}", &html_escape(&p.ipc_codes))
                    .replace("{{cpc_codes}}", &html_escape(&p.cpc_codes))
                    .replace("{{country}}", &html_escape(&p.country))
                    .replace("{{legal_status}}", &inline_legal)
                    .replace("{{id}}", &inline_id)
                    .replace("{{images_json}}", &images_json)
                    .replace("{{pdf_url}}", &inline_pdf),
            )
            .into_response()
        }
        None => (
            StatusCode::NOT_FOUND,
            Html("<h1>专利未找到</h1><a href='/search'>返回搜索</a>".to_string()),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::init_app_state;
    use axum::body::HttpBody as _;

    #[test]
    fn safe_images_json_handles_empty_invalid_and_script_closing_tags() {
        assert_eq!(safe_images_json(""), "[]");
        assert_eq!(safe_images_json("   "), "[]");
        assert_eq!(safe_images_json("not-json"), "[]");
        assert_eq!(safe_images_json("{}"), "[]");
        let sanitized = safe_images_json(r#"["https://example.com/a.png","</script>"]"#);
        assert!(sanitized.starts_with('['));
        assert!(!sanitized.contains("</script>"));
        assert!(sanitized.contains("<\\/script>"));
    }

    #[tokio::test]
    async fn patent_detail_page_renders_valid_js_when_images_empty_and_legal_has_newlines() {
        let tmp = tempfile::NamedTempFile::new().expect("temp db");
        let db_path = tmp.path().to_str().expect("utf8 path");
        let state = init_app_state(db_path).expect("init app state");

        let p = crate::patent::Patent {
            id: "detail-empty-img-test-1".to_string(),
            patent_number: "CN990077665A".to_string(),
            title: "合成测试空附图专利".to_string(),
            abstract_text: "摘要内容".to_string(),
            legal_status: "实质审查\n含\\与'引号'".to_string(),
            images: String::new(),
            ..Default::default()
        };
        state.db.insert_patent(&p).expect("insert synthetic patent");

        let resp = patent_detail_page(Path(p.id.clone()), State(state)).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let mut body = resp.into_body();
        let mut bytes = Vec::new();
        while let Some(chunk) = body.data().await {
            bytes.extend_from_slice(&chunk.expect("html chunk"));
        }
        let html = String::from_utf8(bytes).expect("utf8 html");
        assert!(html.contains("var initImgs = [];"));
        assert!(html.contains("var initialImages = [];"));
        assert!(!html.contains("var initImgs = ;"));
        assert!(!html.contains("var initialImages = ;"));
        assert!(!html.contains("syncManualLegalStatusSelect('实质审查\n"));
        assert!(html.contains("async function loadFullText()"));
    }
}
