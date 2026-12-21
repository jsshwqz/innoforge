//! Step 7: RankAndFilter — 按相似度排序，去重，取 Top-N
//!
//! 类型：CODE

use crate::pipeline::context::{Evidence, PipelineContext, RankedMatch};
use crate::pipeline::steps::parse::tokenize;
use anyhow::Result;
use std::collections::HashSet;

const MAX_TOP_MATCHES: usize = 15;

/// 执行 Step 7
pub async fn execute(ctx: &mut PipelineContext) -> Result<()> {
    let mut seen_keys: HashSet<String> = HashSet::new();
    let mut ranked = Vec::new();

    // 合并 web + patent 结果的 URL 映射
    let url_map: std::collections::HashMap<String, (String, String)> = ctx
        .web_results
        .iter()
        .map(|r| (r.id.clone(), (r.link.clone(), r.snippet.clone())))
        .chain(
            ctx.patent_results
                .iter()
                .map(|r| (r.id.clone(), (r.link.clone(), r.snippet.clone()))),
        )
        .collect();

    for entry in &ctx.similarity_scores {
        let (url, snippet) = url_map.get(&entry.source_id).cloned().unwrap_or_default();
        // 去重优先采用规范化公开号/DOI；无号记录采用完整规范化标题（禁止截断前 30 字误杀同前缀对比文件）
        let dedup_key = if let Some(pn) =
            crate::search::enrichment::extract_patent_number(&entry.source_id, &url)
        {
            format!("pn:{}", pn.to_ascii_uppercase())
        } else {
            let full_title: String = entry
                .source_title
                .chars()
                .filter(|c| !c.is_whitespace() && !c.is_ascii_punctuation())
                .collect::<String>()
                .to_lowercase();
            if !full_title.is_empty() {
                format!("t:{full_title}")
            } else {
                format!("id:{}", entry.source_id)
            }
        };
        if seen_keys.contains(&dedup_key) {
            continue;
        }
        seen_keys.insert(dedup_key);

        let tokens = tokenize(&format!("{} {}", entry.source_title, snippet));

        ranked.push(RankedMatch {
            rank: ranked.len() + 1,
            source_id: entry.source_id.clone(),
            source_title: entry.source_title.clone(),
            source_type: entry.source_type.clone(),
            source_url: url,
            snippet,
            combined_score: entry.combined_score,
            tokens,
        });

        if ranked.len() >= MAX_TOP_MATCHES {
            break;
        }
    }

    // 为高相关及 Top-5 对比文献生成证据 / Generate evidence for top prior-art matches
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    for (idx, m) in ranked.iter().enumerate() {
        if m.combined_score > 0.1 || (idx < 5 && m.combined_score > 0.0) {
            let relation = if m.combined_score > 0.7 {
                "supports" // 高度相似，支撑"已有类似技术"结论
            } else if m.combined_score > 0.3 {
                "partial"
            } else {
                "supports"
            };
            let canonical_source_id =
                crate::search::enrichment::extract_patent_number(&m.source_id, &m.source_url)
                    .unwrap_or_else(|| m.source_id.clone());
            ctx.evidence_chain.push(Evidence {
                id: uuid::Uuid::new_v4().to_string(),
                idea_id: ctx.idea_id.clone(),
                claim: format!(
                    "与现有技术「{}」相似度 {:.0}%",
                    m.source_title,
                    m.combined_score * 100.0
                ),
                source_type: m.source_type.clone(),
                source_id: canonical_source_id,
                source_title: m.source_title.clone(),
                source_url: m.source_url.clone(),
                claim_number: None,
                excerpt: m.snippet.chars().take(500).collect(),
                relation: relation.to_string(),
                confidence: m.combined_score,
                produced_by: "RankAndFilter".to_string(),
                created_at: now.clone(),
            });
        }
    }

    ctx.top_matches = ranked;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::context::{PipelinePatentHit, SimilarityEntry};

    #[tokio::test]
    async fn rank_retains_distinct_patents_sharing_30_char_title_prefix() {
        let mut ctx = PipelineContext::new("rank-test", "双面液冷模块", "测试");
        let shared = "一种用于新能源汽车高功率碳化硅逆变器模块的双面直接微通道液冷散热结构";
        ctx.patent_results = vec![
            PipelinePatentHit {
                id: "patent_local_CN990001011A".into(),
                title: format!("{shared}甲方案"),
                snippet: "采用菱形针翅".into(),
                link: "https://patents.google.com/patent/CN990001011A".into(),
                source: "local_db".into(),
            },
            PipelinePatentHit {
                id: "patent_local_CN990001012A".into(),
                title: format!("{shared}乙方案"),
                snippet: "采用锯齿翅片".into(),
                link: "https://patents.google.com/patent/CN990001012A".into(),
                source: "local_db".into(),
            },
        ];
        ctx.similarity_scores = vec![
            SimilarityEntry {
                source_id: "patent_local_CN990001011A".into(),
                source_title: format!("{shared}甲方案"),
                source_type: "patent".into(),
                tfidf_score: 0.8,
                jaccard_score: 0.8,
                combined_score: 0.8,
            },
            SimilarityEntry {
                source_id: "patent_local_CN990001012A".into(),
                source_title: format!("{shared}乙方案"),
                source_type: "patent".into(),
                tfidf_score: 0.75,
                jaccard_score: 0.75,
                combined_score: 0.75,
            },
        ];
        execute(&mut ctx).await.expect("rank ok");
        assert_eq!(
            ctx.top_matches.len(),
            2,
            "同前缀不同专利不得被 30 字截断误杀"
        );
    }
}
