//! 专利核心类型 / Patent core domain types
//!
//! 自 `src/patent.rs` 迁出（T1.1 缩水版，types-migration-map.md §1「专利核心与检索族」）。
//! 字段、serde 属性与默认值函数逐字保持，仅更换定义位置。

use serde::{Deserialize, Serialize};

/// 专利数据 / Patent data
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Patent {
    #[serde(default = "gen_id")]
    pub id: String,
    pub patent_number: String,
    pub title: String,
    #[serde(default)]
    pub abstract_text: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub claims: String,
    #[serde(default)]
    pub applicant: String,
    #[serde(default)]
    pub inventor: String,
    #[serde(default)]
    pub filing_date: String,
    #[serde(default)]
    pub publication_date: String,
    pub grant_date: Option<String>,
    #[serde(default)]
    pub ipc_codes: String,
    #[serde(default)]
    pub cpc_codes: String,
    #[serde(default)]
    pub priority_date: String,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub kind_code: String,
    pub family_id: Option<String>,
    #[serde(default)]
    pub legal_status: String,
    #[serde(default)]
    pub citations: String,
    #[serde(default)]
    pub cited_by: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub raw_json: String,
    #[serde(default = "now_str")]
    pub created_at: String,
    /// JSON array of image URLs (patent drawings)
    #[serde(default)]
    pub images: String,
    /// PDF download URL
    #[serde(default)]
    pub pdf_url: String,
}

fn gen_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn now_str() -> String {
    chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// 判断标识是否为学术文献主键（DOI / PMID / arXiv / S2 / OpenAlex / LOCAL-PAPER），
/// 供 `enrichment`、`chunker` 与 `db` 统一分流（单一权威入口）。
pub fn is_academic_identifier(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower.starts_with("doi:")
        || lower.starts_with("https://doi.org/")
        || lower.starts_with("http://doi.org/")
        || lower.starts_with("https://dx.doi.org/")
        || lower.starts_with("http://dx.doi.org/")
        || lower.starts_with("10.") && trimmed.contains('/')
        || lower.starts_with("pmid:")
        || lower.starts_with("arxiv:")
        || lower.starts_with("https://arxiv.org/")
        || lower.starts_with("http://arxiv.org/")
        || lower.starts_with("s2:")
        || lower.starts_with("openalex:")
        || lower.starts_with("https://openalex.org/")
        || lower.starts_with("local-paper-")
}

/// 剥离常见学术前缀并返回标准命名空间主键（若输入属于学术文献）。
fn canonical_academic_key(trimmed: &str) -> Option<String> {
    let lower = trimmed.to_ascii_lowercase();

    // 1. DOI（包括 URL、DOI: 前缀、裸 10.xxxx/yyy）
    let maybe_doi = lower
        .strip_prefix("https://doi.org/")
        .or_else(|| lower.strip_prefix("http://doi.org/"))
        .or_else(|| lower.strip_prefix("https://dx.doi.org/"))
        .or_else(|| lower.strip_prefix("http://dx.doi.org/"))
        .or_else(|| lower.strip_prefix("doi:"))
        .map(str::trim)
        .or_else(|| {
            if lower.starts_with("10.") && lower.contains('/') {
                Some(lower.as_str())
            } else {
                None
            }
        });
    if let Some(d) = maybe_doi {
        let cleaned = d.trim_end_matches(['.', ',', ';', ')', ']']).trim();
        if let Some((prefix, suffix)) = cleaned.split_once('/') {
            if prefix.starts_with("10.")
                && prefix.len() >= 7
                && !suffix.trim().is_empty()
                && !prefix.chars().any(char::is_whitespace)
            {
                return Some(format!("DOI:{cleaned}"));
            }
        }
    }

    // 2. PubMed PMID
    if let Some(rest) = lower.strip_prefix("pmid:") {
        let digits: String = rest
            .trim()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if !digits.is_empty() {
            return Some(format!("PMID:{digits}"));
        }
    }

    // 3. arXiv 预印本（去掉版本后缀 v1/v2 与 .pdf 以保证同论文去重）
    let maybe_arxiv = lower
        .strip_prefix("https://arxiv.org/abs/")
        .or_else(|| lower.strip_prefix("http://arxiv.org/abs/"))
        .or_else(|| lower.strip_prefix("https://arxiv.org/pdf/"))
        .or_else(|| lower.strip_prefix("http://arxiv.org/pdf/"))
        .or_else(|| lower.strip_prefix("arxiv:"))
        .map(str::trim);
    if let Some(raw_ax) = maybe_arxiv {
        let no_pdf = raw_ax.strip_suffix(".pdf").unwrap_or(raw_ax);
        let core = no_pdf.split(['?', '#']).next().unwrap_or(no_pdf).trim();
        // 剥离末尾版本号 vN（如 2501.99001v2 -> 2501.99001）
        let stripped = if let Some((base, ver)) = core.rsplit_once('v') {
            if !base.is_empty() && !ver.is_empty() && ver.chars().all(|c| c.is_ascii_digit()) {
                base
            } else {
                core
            }
        } else {
            core
        };
        if !stripped.is_empty() {
            return Some(format!("ARXIV:{stripped}"));
        }
    }

    // 4. Semantic Scholar ID
    if let Some(rest) = lower.strip_prefix("s2:") {
        let s2 = rest.trim();
        if !s2.is_empty() {
            return Some(format!("S2:{s2}"));
        }
    }

    // 5. OpenAlex Work ID
    let maybe_oa = lower
        .strip_prefix("https://openalex.org/")
        .or_else(|| lower.strip_prefix("http://openalex.org/"))
        .or_else(|| lower.strip_prefix("openalex:"))
        .map(str::trim);
    if let Some(oa) = maybe_oa {
        let id_upper = oa
            .split(['?', '#'])
            .next()
            .unwrap_or(oa)
            .trim()
            .to_ascii_uppercase();
        if id_upper
            .strip_prefix('W')
            .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
        {
            return Some(format!("OPENALEX:{id_upper}"));
        }
    }

    // 6. 本地上传学术论文指纹（防止截成伪专利号）
    if lower.starts_with("local-paper-") {
        return Some(trimmed.to_ascii_uppercase());
    }

    None
}

/// 生成供 SQLite 表达式索引 `idx_patents_norm_pn` 范围查询的候选前缀（兼容裸 DOI 与带前缀学术键）。
pub fn canonical_sql_lookup_keys(canonical: &str) -> Vec<String> {
    fn norm(s: &str) -> String {
        s.to_ascii_uppercase()
            .chars()
            .filter(|c| !matches!(c, ' ' | '-' | '.' | '/'))
            .collect()
    }

    let mut keys = Vec::new();
    let mut push_unique = |raw: String| {
        if !raw.is_empty() && !keys.contains(&raw) {
            keys.push(raw);
        }
    };

    push_unique(norm(canonical));
    if let Some(doi) = canonical.strip_prefix("DOI:") {
        push_unique(norm(doi));
        push_unique(norm(&format!("HTTPS:DOIORG{doi}")));
        push_unique(norm(&format!("HTTP:DOIORG{doi}")));
        push_unique(norm(&format!("HTTPS:DXDOIORG{doi}")));
        push_unique(norm(&format!("HTTP:DXDOIORG{doi}")));
    } else if let Some(pmid) = canonical.strip_prefix("PMID:") {
        push_unique(norm(pmid));
    } else if let Some(ax) = canonical.strip_prefix("ARXIV:") {
        push_unique(norm(ax));
        push_unique(norm(&format!("HTTPS:ARXIVORGABS{ax}")));
        push_unique(norm(&format!("HTTP:ARXIVORGABS{ax}")));
        push_unique(norm(&format!("HTTPS:ARXIVORGPDF{ax}")));
        push_unique(norm(&format!("HTTP:ARXIVORGPDF{ax}")));
    } else if let Some(oa) = canonical.strip_prefix("OPENALEX:") {
        push_unique(norm(oa));
        push_unique(norm(&format!("HTTPS:OPENALEXORG{oa}")));
        push_unique(norm(&format!("HTTP:OPENALEXORG{oa}")));
    }
    keys
}

/// Canonical patent / academic record key for deduplication.
/// Recognizes academic namespaces (`DOI:` / `PMID:` / `ARXIV:` / `S2:` / `OPENALEX:`) FIRST
/// so they are never mangled into fake `XX123456` patent numbers.
pub fn canonical_patent_key(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some(acad) = canonical_academic_key(trimmed) {
        return acad;
    }

    let upper = trimmed.to_uppercase();
    let clean: String = upper
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if clean.is_empty() {
        return String::new();
    }

    let bytes = clean.as_bytes();
    let mut i = 0usize;
    while i + 2 < bytes.len() {
        if bytes[i].is_ascii_alphabetic() && bytes[i + 1].is_ascii_alphabetic() {
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j - (i + 2) >= 6 {
                return clean[i..j].to_string();
            }
        }
        i += 1;
    }

    let digits: String = clean.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 8 {
        return digits;
    }
    clean
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FetchPatentRequest {
    pub patent_number: String,
    pub source: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportRequest {
    pub patents: Vec<Patent>,
}

// ── Legal Status 法律状态 ────────────────────────────────────────────────────

/// 专利法律状态查询结果 / Patent legal status result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegalStatusResult {
    pub patent_number: String,
    /// "有效" | "无效" | "审查中" | "公开" | "驳回" | "撤回" | "未知"
    pub current_status: String,
    pub events: Vec<LegalEvent>,
    /// "google_patents" | "lens" | "cnipa_gazette" | "sogou"
    pub source: String,
    pub updated_at: String,
}

/// 单条法律状态事件 / A single legal status event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegalEvent {
    pub date: String,
    /// "公开" | "实审" | "授权" | "缴费" | "驳回" | "无效" | "转让" 等
    pub title: String,
    pub description: String,
}

#[cfg(test)]
mod tests {
    use super::{canonical_patent_key, canonical_sql_lookup_keys, is_academic_identifier};

    #[test]
    fn canonical_key_cn_with_spaces_and_kind() {
        assert_eq!(canonical_patent_key("CN 116401354 A"), "CN116401354");
    }

    #[test]
    fn canonical_key_us_with_kind_digit() {
        assert_eq!(canonical_patent_key("US1234567B2"), "US1234567");
    }

    #[test]
    fn canonical_key_google_patent_url_tail() {
        assert_eq!(
            canonical_patent_key("https://patents.google.com/patent/CN109876543A/zh"),
            "CN109876543"
        );
    }

    #[test]
    fn canonical_key_digits_fallback() {
        assert_eq!(canonical_patent_key("202310123456.7"), "2023101234567");
    }

    #[test]
    fn canonical_key_academic_namespaces_before_patent_regex() {
        assert_eq!(
            canonical_patent_key("10.1234/innoforge.synth.001"),
            "DOI:10.1234/innoforge.synth.001"
        );
        assert_eq!(
            canonical_patent_key("https://doi.org/10.1234/INNOFORGE.SYNTH.001."),
            "DOI:10.1234/innoforge.synth.001"
        );
        assert_eq!(
            canonical_patent_key("DOI: 10.1234/innoforge.synth.001"),
            "DOI:10.1234/innoforge.synth.001"
        );
        assert_eq!(canonical_patent_key("pmid: 99001234"), "PMID:99001234");
        assert_eq!(
            canonical_patent_key("https://arxiv.org/pdf/2501.99001v2.pdf"),
            "ARXIV:2501.99001"
        );
        assert_eq!(
            canonical_patent_key("arXiv:2501.99001v1"),
            "ARXIV:2501.99001"
        );
        assert_eq!(
            canonical_patent_key("https://openalex.org/w1234567890"),
            "OPENALEX:W1234567890"
        );
        assert_eq!(canonical_patent_key("s2:abc123def"), "S2:abc123def");
        assert_eq!(
            canonical_patent_key("local-paper-01abcdef"),
            "LOCAL-PAPER-01ABCDEF"
        );

        assert!(is_academic_identifier("10.1234/innoforge.synth.001"));
        assert!(is_academic_identifier("arXiv:2501.99001v2"));
        assert!(is_academic_identifier("PMID:99001234"));
        assert!(!is_academic_identifier("CN990001001A"));

        let keys = canonical_sql_lookup_keys("DOI:10.1234/innoforge.synth.001");
        assert!(keys.contains(&"DOI:101234INNOFORGESYNTH001".to_string()));
        assert!(keys.contains(&"101234INNOFORGESYNTH001".to_string()));
        assert!(keys.contains(&"HTTPS:DOIORG101234INNOFORGESYNTH001".to_string()));
        assert!(keys.contains(&"HTTPS:DXDOIORG101234INNOFORGESYNTH001".to_string()));
    }
}
