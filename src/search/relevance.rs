//! 在线检索相关性判定 / Online relevance scoring（MA1 抽出）
//!
//! 三个函数逐字迁自 `src/routes/search.rs`（原私有），供 SerpAPI provider 与后续 MA2 多源
//! 合并复用。判定阈值（45/62/40）、停用词表、bigram 权重全部未改，因此同一条 (query, 结果)
//! 的打分与放行结论与迁移前逐字一致。
//!
//! 注意：`src/pipeline/steps/search.rs::contains_cjk` 是 types-migration-map.md §4 第 3 项登记的
//! 另一份实现，但它**多覆盖了扩展 A 区 `U+3400..U+4DBF`**，与本函数并非同形；
//! 归并会改变流水线分支走向，属 T2.2 的裁决项，MA1 不动。
//!
//! **MA2a 追加** [`rank_and_gate_hits`]：把原先内联在 `SerpApiProvider::outcome_patents` 里的
//! 「映射 → 入库缓存 → hybrid 打分 → 放行 → 中文过滤 → 去重排序」整段抽成单一出处，
//! 供 Google Patents XHR 源共用（AGENTS.md 2.2 禁止同类实现出现第二份）。
//! 打分公式、阈值、过滤先后次序与 MA1 逐字相同，等价性由 `providers::serpapi` 的
//! `outcome_patents_match_legacy_mapping`（对**迁移前**参照实现逐字段比对）继续锁死。

use crate::db::Database;
use crate::patent::Patent;
use crate::search::merge::dedup_patent_summaries;
use crate::types::search::PatentSummary;

/// 检查字符串是否包含中文字符
pub fn contains_cjk(s: &str) -> bool {
    s.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
}

/// 从查询词中提取检索关键词单元。
///
/// 1. 若查询词包含空格（如英文多词或用户显式输入了空格），按空格切分，保留既有行为；
/// 2. 若查询词为连续无空格的中文长句（字数 > 4）：
///    - 剥离专利模板停用词与虚词（如「一种」、「基于」、「用于」、「关于」、「具有」、「带有」、
///      「及其」、「以及」、「通过」、「包括」、「之中」、「之」、「的」、「装置」、「系统」、
///      「方法」、「设备」、「结构」、「部件」、「组件」、「机构」、「功能」、「技术」、「带」、
///      「有」等）；
///    - 提取有意义的技术关键词单元（长度 >= 2）；
///    - 长度 >= 4 的复合词进一步拆解出 2 字符核心子词（例如「润滑油嘴」拆解出「润滑」、「油嘴」）；
///    - 始终将原始 query 保留在首位，确保完全匹配该长句的结果具有最高排序权重。
pub fn extract_query_words(q: &str) -> Vec<String> {
    let whitespace_tokens: Vec<String> = q
        .split_whitespace()
        .filter(|w| !w.is_empty())
        .map(|w| w.to_string())
        .collect();

    if whitespace_tokens.len() > 1 || !contains_cjk(q) || q.chars().count() <= 4 {
        return whitespace_tokens;
    }

    const NOISE_WORDS: &[&str] = &[
        "一种", "基于", "用于", "关于", "具有", "带有", "及其", "以及", "通过", "包括", "之中",
        "之", "的", "装置", "系统", "方法", "设备", "结构", "部件", "组件", "机构", "功能", "技术",
        "带", "有",
    ];

    let mut cleaned = q.to_string();
    for nw in NOISE_WORDS {
        cleaned = cleaned.replace(nw, " ");
    }

    let chunks: Vec<&str> = cleaned
        .split_whitespace()
        .filter(|w| w.chars().count() >= 2)
        .collect();

    let mut terms: Vec<String> = Vec::new();
    terms.push(q.trim().to_string());

    for chunk in chunks {
        if !terms.contains(&chunk.to_string()) {
            terms.push(chunk.to_string());
        }
        let char_count = chunk.chars().count();
        if char_count >= 4 {
            let chars: Vec<char> = chunk.chars().collect();
            let sub1: String = chars.iter().take(2).collect();
            let sub2: String = chars
                .iter()
                .skip(char_count.saturating_sub(2))
                .take(2)
                .collect();
            if !terms.contains(&sub1) {
                terms.push(sub1);
            }
            if !terms.contains(&sub2) {
                terms.push(sub2);
            }
        }
    }

    terms
}

/// 计算文本相似度分数（用于在线搜索排序和过滤）
pub fn calculate_online_relevance(
    query: &str,
    title: &str,
    abstract_text: &str,
    applicant: &str,
    inventor: &str,
) -> f64 {
    let q = query.trim().to_lowercase();
    let t = title.trim().to_lowercase();
    let a = abstract_text.trim().to_lowercase();
    let app = applicant.trim().to_lowercase();
    let inv = inventor.trim().to_lowercase();

    let mut score = 30.0;

    // Title matching (most important, max +50)
    if t == q {
        score += 50.0;
    } else if t.contains(&q) {
        score += 35.0;
    } else {
        // Word-level matching in title
        let q_words = extract_query_words(&q);
        if !q_words.is_empty() {
            let matches = q_words.iter().filter(|w| t.contains(w.as_str())).count();
            score += (matches as f64 / q_words.len() as f64) * 30.0;
        }
        // Chinese bigram matching
        let q_chars: Vec<char> = q
            .chars()
            .filter(|c| ('\u{4E00}'..='\u{9FFF}').contains(c))
            .collect();
        if q_chars.len() >= 2 {
            let q_bigrams: Vec<String> = q_chars.windows(2).map(|w| w.iter().collect()).collect();
            let t_chars: Vec<char> = t
                .chars()
                .filter(|c| ('\u{4E00}'..='\u{9FFF}').contains(c))
                .collect();
            let t_bigrams: Vec<String> = if t_chars.len() >= 2 {
                t_chars.windows(2).map(|w| w.iter().collect()).collect()
            } else {
                vec![]
            };
            if !q_bigrams.is_empty() && !t_bigrams.is_empty() {
                let matches = q_bigrams.iter().filter(|bg| t_bigrams.contains(bg)).count();
                score += (matches as f64 / q_bigrams.len() as f64) * 25.0;
            }
        } else if !q_chars.is_empty() {
            let matches = q_chars.iter().filter(|c| t.contains(**c)).count();
            score += (matches as f64 / q_chars.len() as f64) * 20.0;
        }
    }

    // Abstract matching (secondary, max +15)
    if a.contains(&q) {
        score += 15.0;
    } else {
        let q_words = extract_query_words(&q);
        if !q_words.is_empty() {
            let matches = q_words.iter().filter(|w| a.contains(w.as_str())).count();
            score += (matches as f64 / q_words.len() as f64) * 10.0;
        }
        let q_chars: Vec<char> = q
            .chars()
            .filter(|c| ('\u{4E00}'..='\u{9FFF}').contains(c))
            .collect();
        if q_chars.len() >= 2 {
            let q_bigrams: Vec<String> = q_chars.windows(2).map(|w| w.iter().collect()).collect();
            let a_chars: Vec<char> = a
                .chars()
                .filter(|c| ('\u{4E00}'..='\u{9FFF}').contains(c))
                .collect();
            let a_bigrams: Vec<String> = if a_chars.len() >= 2 {
                a_chars.windows(2).map(|w| w.iter().collect()).collect()
            } else {
                vec![]
            };
            if !q_bigrams.is_empty() && !a_bigrams.is_empty() {
                let matches = q_bigrams.iter().filter(|bg| a_bigrams.contains(bg)).count();
                score += (matches as f64 / q_bigrams.len() as f64) * 8.0;
            }
        }
    }

    // Applicant matching (bonus, max +5)
    if app.contains(&q) {
        score += 5.0;
    }

    // Inventor matching (bonus, max +15) — 用于中文发明人姓名搜索
    if inv.contains(&q) || q.contains(&inv) {
        score += 15.0;
    }

    score.min(100.0)
}

/// 判断在线搜索结果的关联性，发明人姓名匹配时直接放行
pub fn is_online_result_relevant(
    query: &str,
    title: &str,
    abstract_text: &str,
    content_score: f64,
    is_cn_query: bool,
    inventor: &str,
) -> bool {
    is_online_result_relevant_cross_lingual(
        query,
        None,
        title,
        abstract_text,
        content_score,
        is_cn_query,
        inventor,
    )
}

/// 跨语种相关性门禁：当中文查询附带英文扩写词 `expanded_en` 且候选为英文文献/专利时，
/// 改用扩写英文词评估相关度，杜绝因中文词项无法匹配英文摘要而一刀切误杀高分 US/EP/WO 与 SCI 论文。
pub fn is_online_result_relevant_cross_lingual(
    query: &str,
    expanded_en: Option<&str>,
    title: &str,
    abstract_text: &str,
    content_score: f64,
    is_cn_query: bool,
    inventor: &str,
) -> bool {
    let q = query.trim();
    if q.is_empty() {
        return false;
    }
    let t = title.to_lowercase();
    let a = abstract_text.to_lowercase();
    let ql = q.to_lowercase();

    // 发明人姓名直接匹配：查询词命中的发明人姓名，直接放行
    let inv_lower = inventor.to_lowercase();
    if !inv_lower.is_empty()
        && q.chars()
            .all(|c| c.is_ascii_alphabetic() || c.is_whitespace())
    {
        // 英文姓名：双向包含检查（查询包含发明人，或发明人包含查询）
        if inv_lower.contains(&ql) || ql.contains(&inv_lower) {
            return true;
        }
    }
    // 中文姓名/拼音：查询词中的每个字都出现在发明人字段中
    if !inv_lower.is_empty() {
        let q_clean: String = q.chars().filter(|c| !c.is_ascii_punctuation()).collect();
        if q_clean.chars().all(|c| {
            c.is_ascii_alphabetic() || c.is_ascii_digit() || ('\u{4E00}'..='\u{9FFF}').contains(&c)
        }) && q_clean.len() >= 2
        {
            let all_in_inventor = q_clean.chars().all(|c| inv_lower.contains(c));
            if all_in_inventor {
                return true;
            }
        }
    }

    // 直接匹配优先保留
    if t.contains(&ql) || a.contains(&ql) {
        return true;
    }

    let result_has_cjk = contains_cjk(title) || contains_cjk(abstract_text);

    // 中文查询 + 英文扩写词 + 英文结果：按英文扩写词项判定相关度，防止中文词项错配误杀
    if is_cn_query && !result_has_cjk {
        if let Some(en_raw) = expanded_en.map(str::trim).filter(|s| !s.is_empty()) {
            let en_terms: Vec<String> = en_raw
                .to_lowercase()
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
                .filter(|w| w.len() >= 3)
                .filter(|w| {
                    !matches!(
                        *w,
                        "and"
                            | "for"
                            | "the"
                            | "with"
                            | "from"
                            | "using"
                            | "based"
                            | "method"
                            | "device"
                            | "system"
                            | "patent"
                            | "apparatus"
                    )
                })
                .map(str::to_string)
                .collect();
            if !en_terms.is_empty() {
                let haystack = format!("{t} {a}");
                let matched = en_terms
                    .iter()
                    .filter(|term| haystack.contains(term.as_str()))
                    .count();
                let required = if en_terms.len() <= 2 { 1 } else { 2 };
                return matched >= required;
            }
        }
    }

    // 中文查询：门槛与核心词放行（避免无关英文噪声，同时支持中文长句检索）
    if is_cn_query {
        let q_words = extract_query_words(&ql);
        // 若从长查询中抽取出了多个核心技术单元（如「测温」、「润滑油嘴」等）
        if q_words.len() >= 3 {
            let haystack = format!("{t} {a}");
            let core_words = &q_words[1..];
            let matched = core_words
                .iter()
                .filter(|term| haystack.contains(term.as_str()))
                .count();
            // 命中至少 1 个核心词即放行（2026-11-05 从「≥2 或过半」放宽）：
            // 上游 Google Patents 已按整句检索排序，本页 10 条本就是候选相关结果；
            // 旧判据把「润滑」「测温」只中其一的专利（如风电变速器润滑油监测、
            // 排油烟风机自动加油）整页杀掉，用户观感「67 条却每页只有 2 条」。
            // 0 命中（如折叠屏转轴专利不含任何核心词）仍由下方分数门槛拦截。
            if matched >= 1 {
                return true;
            }
        }

        if result_has_cjk {
            return content_score >= 45.0;
        }
        return content_score >= 62.0;
    }

    // 英文/国际查询：多词技术查询至少命中两个查询词
    let query_terms: Vec<&str> = ql
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() >= 3)
        .filter(|w| {
            !matches!(
                *w,
                "patent"
                    | "device"
                    | "method"
                    | "system"
                    | "apparatus"
                    | "mobile"
                    | "phone"
                    | "electronic"
            )
        })
        .collect();
    if query_terms.len() >= 2 {
        let haystack = format!("{t} {a}");
        let matched = query_terms
            .iter()
            .filter(|term| haystack.contains(**term))
            .count();
        let required_matches = if query_terms.len() <= 3 {
            query_terms.len()
        } else {
            (query_terms.len() * 2).div_ceil(3)
        };
        if matched < required_matches {
            return false;
        }
    }

    content_score >= 40.0
}

/// 判断在线结果的申请人字段是否直接匹配查询词（忽略空白与中英文括号形态差异）。
///
/// 解决企业/高校申请人检索时标题与摘要通常不含公司名称、被正文相关度门槛（45 分）整页误杀的问题。
fn applicant_matches_online_query(query: &str, applicant: &str) -> bool {
    let normalize = |s: &str| -> String {
        s.chars()
            .filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')' | '（' | '）'))
            .collect::<String>()
            .to_lowercase()
    };
    let nq = normalize(query);
    let na = normalize(applicant);
    if nq.chars().count() < 2 || na.chars().count() < 2 {
        return false;
    }
    na.contains(&nq) || (na.chars().count() >= 4 && nq.contains(&na))
}

/// 在线源命中行的统一处理链路（MA2a 自 `SerpApiProvider::outcome_patents` 抽出，逐步骤等价）：
///
/// 1. `to_patent` 把该源的一条原始记录映射为域内 [`Patent`]（各源字段名不同，映射归各源自己）；
/// 2. 空标题丢弃（旧行为）；
/// 3. `db.insert_patent` 缓存入库，用**真实 stored id** 回填 `summary.id`（入库失败降级用原 uuid 并 warn）；
/// 4. 位置分 `(98 - idx*3).max(30)`、内容分 [`calculate_online_relevance`]、
///    放行判定 [`is_online_result_relevant`]（CN 阈值 45/62）、
///    混合分 `pos*0.4 + content*0.6`（封顶 100）、`score_source` 文案 `hybrid(pos:{:.0}+content:{:.0})`；
/// 5. 中文语境下若存在标题/摘要含 CJK 的条目，则只保留它们（PRD N2「要中文给中文」）；
/// 6. [`dedup_patent_summaries`] 规范化公开号去重并按分数降序。
///
/// `source_label` 只进日志，不进任何对外字段。
pub fn rank_and_gate_hits<F>(
    db: &Database,
    source_label: &str,
    keyword: &str,
    cn_query: bool,
    rows: &[serde_json::Value],
    to_patent: F,
) -> Vec<PatentSummary>
where
    F: Fn(&serde_json::Value) -> Patent,
{
    rank_and_gate_hits_with_options(
        db,
        source_label,
        keyword,
        cn_query,
        None,
        false,
        rows,
        to_patent,
    )
}

/// 带跨语种扩写与英文结果保留开关的打分/门禁流水线（Retrieval 2.0）：
/// 当 `keep_english_alongside_zh == true` 或 `expanded_en.is_some()` 时，
/// 严禁因出现 1 条中文记录就一刀切丢弃高分英文 US/EP/WO 专利与 SCI 论文。
#[allow(clippy::too_many_arguments)]
pub fn rank_and_gate_hits_with_options<F>(
    db: &Database,
    source_label: &str,
    keyword: &str,
    cn_query: bool,
    expanded_en: Option<&str>,
    keep_english_alongside_zh: bool,
    rows: &[serde_json::Value],
    to_patent: F,
) -> Vec<PatentSummary>
where
    F: Fn(&serde_json::Value) -> Patent,
{
    let mut patents: Vec<PatentSummary> = Vec::new();
    let mut skip_sync_cache = db.is_bulk_write_active();
    if skip_sync_cache && !rows.is_empty() {
        tracing::info!(
            "Bulk DB import active; skipping synchronous cache writes for {} ({} rows) to keep search responsive",
            source_label,
            rows.len()
        );
    }
    for (idx, row) in rows.iter().enumerate() {
        let p = to_patent(row);
        if p.title.is_empty() {
            continue;
        }
        let saved_id = if skip_sync_cache {
            // 后台批量导入占写锁期间走无锁 WAL 只读连接复用已有主键，彻底避免 10×15s 串行 SQLITE_BUSY 阻塞检索
            if !p.patent_number.trim().is_empty() {
                db.find_patent_by_number(&p.patent_number)
                    .ok()
                    .flatten()
                    .map(|existing| existing.id)
                    .unwrap_or_else(|| p.id.clone())
            } else {
                p.id.clone()
            }
        } else {
            match db.insert_patent(&p) {
                Ok(id) => {
                    crate::db::vector::try_compute_and_save_embedding(
                        db,
                        &id,
                        &format!("{} {}", p.title, p.abstract_text),
                    );
                    id
                }
                Err(e) => {
                    let msg = e.to_string();
                    tracing::warn!(
                        "Failed to cache {} patent {}: {}",
                        source_label,
                        p.patent_number,
                        msg
                    );
                    let lower = msg.to_lowercase();
                    if lower.contains("locked") || lower.contains("busy") {
                        // 遇 SQLITE_BUSY 立即熔断本批次剩余同步缓存，防止连续 N 条各空等 5s 拖垮全站
                        skip_sync_cache = true;
                    }
                    p.id.clone()
                }
            }
        };
        // Hybrid relevance: position + content matching
        let position_score = (98.0 - idx as f64 * 3.0).max(30.0);
        let content_score = calculate_online_relevance(
            keyword,
            &p.title,
            &p.abstract_text,
            &p.applicant,
            &p.inventor,
        );
        tracing::debug!(
            "{} filter: query={}, title={}, applicant={}, inventor={}, content_score={:.1}",
            source_label,
            keyword,
            &p.title,
            &p.applicant,
            &p.inventor,
            content_score
        );
        let applicant_hit = applicant_matches_online_query(keyword, &p.applicant);
        if !applicant_hit
            && !is_online_result_relevant_cross_lingual(
                keyword,
                expanded_en,
                &p.title,
                &p.abstract_text,
                content_score,
                cn_query,
                &p.inventor,
            )
        {
            continue;
        }
        let score = (position_score * 0.4 + content_score * 0.6).min(100.0);
        let source = format!(
            "hybrid(pos:{:.0}+content:{:.0})",
            position_score, content_score
        );
        let title_to_use = match db.get_patent(&saved_id) {
            Ok(Some(existing))
                if existing
                    .title
                    .chars()
                    .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) =>
            {
                existing.title
            }
            _ => p.title.clone(),
        };
        patents.push(PatentSummary {
            id: saved_id,
            patent_number: p.patent_number.clone(),
            title: title_to_use,
            abstract_text: p.abstract_text.clone(),
            applicant: p.applicant.clone(),
            inventor: p.inventor.clone(),
            matched_fields: None,
            filing_date: p.filing_date.clone(),
            country: p.country.clone(),
            relevance_score: Some(score),
            score_source: Some(source),
        });
    }
    if cn_query && !keep_english_alongside_zh && expanded_en.is_none() {
        let zh_patents: Vec<PatentSummary> = patents
            .iter()
            .filter(|p| contains_cjk(&p.title) || contains_cjk(&p.abstract_text))
            .cloned()
            .collect();
        if !zh_patents.is_empty() {
            patents = zh_patents;
        }
    }
    dedup_patent_summaries(patents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intl_relevance_rejects_generic_phone_results_for_specific_hinge_query() {
        let query = "foldable phone hinge dustproof patent";
        assert!(!is_online_result_relevant(
            query,
            "mobile phone",
            "A mobile phone includes a touch screen and a camera.",
            42.0,
            false,
            "",
        ));
    }

    #[test]
    fn intl_relevance_rejects_results_missing_specific_constraint_terms() {
        let query = "foldable phone hinge dustproof patent";
        assert!(!is_online_result_relevant(
            query,
            "mobile phone",
            "A foldable mobile communication terminal has a biaxial hinge device.",
            60.0,
            false,
            "",
        ));
    }

    #[test]
    fn intl_relevance_keeps_specific_hinge_results() {
        let query = "foldable phone hinge dustproof patent";
        assert!(is_online_result_relevant(
            query,
            "Dustproof hinge for a foldable electronic device",
            "The hinge blocks dust ingress while the foldable phone opens and closes.",
            52.0,
            false,
            "",
        ));
    }

    /// 中文查询的阈值分档（45 / 62）是旧代码行为，锁死防止「迁移顺手调参」。
    /// 用例特意让标题不含完整查询词，否则会在「直接匹配优先保留」分支提前返回。
    #[test]
    fn cn_thresholds_are_preserved() {
        // 标题含中文 → 门槛 45
        assert!(is_online_result_relevant(
            "固态电池",
            "一种新型电池结构",
            "",
            45.0,
            true,
            "张三",
        ));
        assert!(!is_online_result_relevant(
            "固态电池",
            "一种新型电池结构",
            "",
            44.9,
            true,
            "张三",
        ));
        // 标题无中文 → 门槛抬到 62
        assert!(is_online_result_relevant(
            "固态电池",
            "Solid State Cell",
            "",
            62.0,
            true,
            "",
        ));
        assert!(!is_online_result_relevant(
            "固态电池",
            "Solid State Cell",
            "",
            61.9,
            true,
            "",
        ));
    }

    /// 发明人命中直接放行（PRD N2 的姓名精确检索锚点）。
    #[test]
    fn inventor_match_bypasses_score_gate() {
        assert!(is_online_result_relevant(
            "Zhang San",
            "unrelated title",
            "nothing here",
            5.0,
            false,
            "Zhang San",
        ));
        assert!(!is_online_result_relevant(
            "Zhang San",
            "unrelated title",
            "nothing here",
            5.0,
            false,
            "Li Si",
        ));
    }

    /// 打分上限 100 与基础分 30 未变。
    /// （基础分用例特意给非空 inventor：旧代码对空 inventor 会因 `q.contains("")` 恒真而加 15 分，
    /// 那是既有行为，不在 MA1 改动。）
    #[test]
    fn score_bounds_are_preserved() {
        assert_eq!(
            30.0,
            calculate_online_relevance("abc", "xyz", "", "", "zzz")
        );
        assert_eq!(
            100.0,
            calculate_online_relevance("固态电池", "固态电池", "固态电池", "固态电池", "固态电池")
        );
        // 空 inventor 的既有行为：`q.contains(&inv)` 对空串恒真 → +15
        assert_eq!(45.0, calculate_online_relevance("abc", "xyz", "", "", ""));
    }

    #[test]
    fn extract_query_words_handles_chinese_long_queries_and_preserves_short() {
        // 短词保持原样
        assert_eq!(vec!["固态电池"], extract_query_words("固态电池"));
        // 带空格保持原样
        assert_eq!(
            vec!["润滑油嘴", "测温"],
            extract_query_words("润滑油嘴 测温")
        );
        // 英文保持原样
        assert_eq!(
            vec!["lithium", "battery"],
            extract_query_words("lithium battery")
        );

        // 中文无空格长句：自动剔除模板停用词并提取核心单元
        let words = extract_query_words("一种带测温功能的润滑油嘴");
        assert!(words.contains(&"一种带测温功能的润滑油嘴".to_string()));
        assert!(words.contains(&"测温".to_string()));
        assert!(words.contains(&"润滑油嘴".to_string()));
        assert!(words.contains(&"润滑".to_string()));
        assert!(words.contains(&"油嘴".to_string()));
    }

    #[test]
    fn long_chinese_query_relevant_results_pass_and_noise_rejected() {
        let q = "一种带测温功能的润滑油嘴";

        // 相关结果必须放行
        let relevant_title = "智能测温润滑油嘴";
        let relevant_abs = "本实用新型公开了一种智能测温润滑油嘴，包括油嘴本体和温度传感器。";
        let score = calculate_online_relevance(q, relevant_title, relevant_abs, "", "zzz");
        assert!(
            is_online_result_relevant(q, relevant_title, relevant_abs, score, true, "zzz"),
            "相关专利不应被门禁误杀：score={score}"
        );

        // 部分命中结果（只中「润滑」一个核心词）也必须放行——
        // 2026-11-05 放宽：旧判据「≥2 或过半」把这类上游已排序的域内相关专利整页杀掉，
        // 用户观感「67 条却每页只有 2 条」。这里用刻意低于门槛的 score 证明放行
        // 走的是核心词规则而非分数规则。
        let partial_title = "一种风电变速器的润滑油在线监测方法";
        let partial_abs = "基于磨损、润滑油理化性能进行监测。";
        assert!(
            is_online_result_relevant(q, partial_title, partial_abs, 30.0, true, "zzz"),
            "命中 1 个核心词即应放行（不依赖分数）"
        );

        // 无关噪声仍然被严格拒绝
        let noise_title = "一种折叠屏手机转轴结构";
        let noise_abs = "本发明涉及移动终端技术领域，公开了一种折叠转轴组件。";
        let score_noise = calculate_online_relevance(q, noise_title, noise_abs, "", "zzz");
        assert!(
            !is_online_result_relevant(q, noise_title, noise_abs, score_noise, true, "zzz"),
            "无关噪声专利必须被拦截：score={score_noise}"
        );
    }

    #[test]
    fn rank_and_gate_skips_sync_writes_when_bulk_import_active() {
        let db = Database::init(":memory:").expect("init db");
        let _guard = db.begin_bulk_write();
        assert!(db.is_bulk_write_active());
        let rows = vec![serde_json::json!({
            "patent_number": "CN990992A",
            "title": "一种绿色建材低碳胶凝材料",
            "abstract": "绿色建材配方与制备工艺"
        })];
        let hits = rank_and_gate_hits(&db, "test_provider", "绿色建材", true, &rows, |row| {
            Patent {
                id: "ephemeral-1".into(),
                patent_number: row["patent_number"].as_str().unwrap_or("").into(),
                title: row["title"].as_str().unwrap_or("").into(),
                abstract_text: row["abstract"].as_str().unwrap_or("").into(),
                ..Default::default()
            }
        });
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].patent_number, "CN990992A");
        // 批量写入期间不得抢占写锁写入缓存行
        assert!(db.get_patent("CN990992A").expect("get").is_none());
        drop(_guard);
        assert!(!db.is_bulk_write_active());
    }

    #[test]
    fn rank_and_gate_preserves_applicant_match_with_cjk_parens() {
        let db = Database::init(":memory:").expect("init db");
        let rows = vec![serde_json::json!({
            "patent_number": "CN990995A",
            "title": "一种再生骨料低碳混凝土制备工艺",
            "abstract": "本发明涉及装配式建筑材料拌合工艺。",
            "applicant": "星辰(广东)绿色建筑材料有限公司",
            "inventor": "王某"
        })];
        let hits = rank_and_gate_hits(
            &db,
            "test_provider",
            "星辰（广东）绿色建筑材料有限公司",
            true,
            &rows,
            |row| Patent {
                id: "app-match-1".into(),
                patent_number: row["patent_number"].as_str().unwrap_or("").into(),
                title: row["title"].as_str().unwrap_or("").into(),
                abstract_text: row["abstract"].as_str().unwrap_or("").into(),
                applicant: row["applicant"].as_str().unwrap_or("").into(),
                inventor: row["inventor"].as_str().unwrap_or("").into(),
                ..Default::default()
            },
        );
        assert_eq!(
            hits.len(),
            1,
            "申请人名命中（含中英文括号归一化）时不得被标题/摘要门槛误杀"
        );
        assert_eq!(hits[0].patent_number, "CN990995A");
    }

    #[test]
    fn cross_lingual_gate_keeps_relevant_english_and_rejects_noise() {
        let q = "双面水冷钛合金骨科植入物表面抗菌涂层";
        let expanded =
            "double-sided liquid cooling titanium alloy orthopedic implant antibacterial coating";
        assert!(
            is_online_result_relevant_cross_lingual(
                q,
                Some(expanded),
                "Antibacterial coating on titanium alloy orthopedic implant",
                "Surface modification improves osseointegration and prevents biofilm formation.",
                10.0,
                true,
                "",
            ),
            "附带英文扩写词时，命核心英文词的高相关英文文献必须放行"
        );
        assert!(
            !is_online_result_relevant_cross_lingual(
                q,
                Some(expanded),
                "Foldable smartphone display hinge assembly",
                "A dustproof mechanical hinge for mobile phones.",
                10.0,
                true,
                "",
            ),
            "无关英文噪声必须继续被拦截"
        );
    }

    #[test]
    fn rank_and_gate_keeps_english_papers_alongside_chinese_hit() {
        let db = Database::init(":memory:").expect("init db");
        let rows = vec![
            serde_json::json!({
                "patent_number": "CN990001011A",
                "title": "钛合金骨科植入物抗菌涂层",
                "abstract": "一种双面水冷辅助制备的抗菌涂层。"
            }),
            serde_json::json!({
                "patent_number": "OPENALEX:W9990001",
                "title": "Antibacterial titanium alloy orthopedic implant coating",
                "abstract": "Liquid cooling assisted deposition of antibacterial coating on titanium alloy."
            }),
        ];
        let hits = rank_and_gate_hits_with_options(
            &db,
            "test_cross_lingual",
            "双面水冷钛合金骨科植入物表面抗菌涂层",
            true,
            Some("double-sided liquid cooling titanium alloy orthopedic implant antibacterial coating"),
            true,
            &rows,
            |row| Patent {
                id: row["patent_number"].as_str().unwrap_or("").into(),
                patent_number: row["patent_number"].as_str().unwrap_or("").into(),
                title: row["title"].as_str().unwrap_or("").into(),
                abstract_text: row["abstract"].as_str().unwrap_or("").into(),
                ..Default::default()
            },
        );
        let pns: Vec<&str> = hits.iter().map(|h| h.patent_number.as_str()).collect();
        assert!(pns.contains(&"CN990001011A"), "应保留中文命中: {pns:?}");
        assert!(
            pns.contains(&"OPENALEX:W9990001"),
            "绝不可因出现 1 条中文命中就误杀英文 US/EP/SCI 结果: {pns:?}"
        );
    }
}
