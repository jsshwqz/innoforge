//! 批量 FTO（自由实施）侵权风险扫描与自动规避设计（Design-Around）引擎。
//!
//! 遵循“全面覆盖原则”与“等同原则”，并严格区分专利法律状态：
//! - 已失效/撤回/终止/无效专利直接标绿（可自由实施）；
//! - 全部覆盖有效独立权利要求特征 -> 红色高危 (`high_red`)；
//! - 仅 1 项特征为近似等同替换 -> 黄色等同预警 (`warn_yellow`)；
//! - 缺少至少 1 项必要技术特征 -> 绿色安全 (`safe_green`)。

use crate::ai::oa_matrix::split_atomic_features;
use crate::patent::{FeatureCard, Patent};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DesignAroundOption {
    pub title: String,
    pub approach: String,
    pub bom_cost_impact: String,
    pub performance_impact: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FtoHit {
    pub patent_number: String,
    pub title: String,
    pub legal_status: String,
    /// `"high_red"` | `"warn_yellow"` | `"safe_green"`
    pub risk_level: String,
    pub matched_features: Vec<String>,
    pub equivalent_features: Vec<String>,
    pub missing_features: Vec<String>,
    pub rationale: String,
    pub design_arounds: Vec<DesignAroundOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FtoScanReport {
    pub status: String,
    pub idea_id: String,
    pub scanned_count: usize,
    pub high_risk_count: usize,
    pub warn_count: usize,
    pub safe_count: usize,
    pub hits: Vec<FtoHit>,
    pub summary: String,
}

/// 判断专利法律状态是否为“已失效/可自由实施”。
pub fn is_patent_inactive(legal_status: &str) -> bool {
    if matches!(
        crate::search::providers::epo_ops::LegalStatus::from_str_lossy(legal_status),
        crate::search::providers::epo_ops::LegalStatus::Expired
            | crate::search::providers::epo_ops::LegalStatus::Rejected
    ) {
        return true;
    }
    let lower = legal_status.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return false;
    }
    const INACTIVE_MARKERS: &[&str] = &[
        "失效",
        "撤回",
        "终止",
        "无效",
        "驳回",
        "视撤",
        "过期",
        "期满",
        "expired",
        "expiration",
        "withdrawn",
        "rejected",
        "invalid",
        "lapsed",
        "revoked",
        "abandoned",
        "cease",
    ];
    INACTIVE_MARKERS.iter().any(|m| lower.contains(m))
}

/// 提取权利要求 1（独立权利要求）片段。
pub fn extract_claim_one(claims: &str) -> String {
    let trimmed = claims.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let mut lines = Vec::new();
    for line in trimmed.lines() {
        let t = line.trim();
        if !lines.is_empty()
            && (t.starts_with("2.") || t.starts_with("2、") || t.starts_with("根据权利要求"))
        {
            break;
        }
        lines.push(t);
    }
    lines.join("\n")
}

fn cjk_bigrams(text: &str) -> HashSet<String> {
    let chars: Vec<char> = text
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_ascii_punctuation())
        .collect();
    let mut set = HashSet::new();
    for w in chars.windows(2) {
        set.insert(w.iter().collect());
    }
    set
}

fn feature_overlap_ratio(feature: &str, solution_bigrams: &HashSet<String>) -> f64 {
    let f_bg = cjk_bigrams(feature);
    if f_bg.is_empty() {
        return 0.0;
    }
    let hits = f_bg
        .iter()
        .filter(|g| solution_bigrams.contains(*g))
        .count();
    (hits as f64) / (f_bg.len() as f64)
}

/// 为标红/标黄碰撞专利生成 3 套按技术领域自适应、锚定真实命中权利要求特征的规避设计方向。
pub fn build_design_around_options(
    patent_number: &str,
    key_features: &[String],
) -> Vec<DesignAroundOption> {
    let target = key_features
        .first()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("核心必要技术特征");
    let joined = key_features.join(" ");

    let is_chem_bio = [
        "电池",
        "电解",
        "材料",
        "涂层",
        "配方",
        "合金",
        "催化",
        "聚合物",
        "溶液",
        "植入",
        "抗菌",
        "蛋白",
        "制剂",
        "药",
        "电极",
    ]
    .iter()
    .any(|kw| joined.contains(kw));
    let is_software = [
        "算法",
        "模型",
        "神经网络",
        "识别",
        "分类",
        "调度",
        "协议",
        "数据",
        "加密",
        "推理",
        "特征提取",
        "软件",
    ]
    .iter()
    .any(|kw| joined.contains(kw));
    let is_electronic = [
        "电路",
        "芯片",
        "传感器",
        "光",
        "激光",
        "波导",
        "电源",
        "信号",
        "天线",
        "功率",
        "MOS",
        "晶体管",
        "控制",
    ]
    .iter()
    .any(|kw| joined.contains(kw));

    if is_chem_bio {
        return vec![
            DesignAroundOption {
                title: format!("方案 A（组分/配比替代 — 规避 {patent_number}）"),
                approach: format!(
                    "围绕「{target}」替换关键活性组分/基体体系或脱离其限定含量区间，并通过对照实验验证技术效果不落入等同范围。"
                ),
                bom_cost_impact: "【待配方试产与原料询价评估】".to_string(),
                performance_impact: "需通过理化/耐久性实验复核关键性能指标".to_string(),
            },
            DesignAroundOption {
                title: format!("方案 B（工艺路径重构 — 规避 {patent_number}）"),
                approach: format!(
                    "将「{target}」限定的制备工序、温压窗口或前驱体反应路径拆解重组，使产品微结构或步骤顺序产生实质性区别。"
                ),
                bom_cost_impact: "【待工艺节拍与良率评估】".to_string(),
                performance_impact: "重点核验批次一致性与接口可靠性".to_string(),
            },
            DesignAroundOption {
                title: format!("方案 C（省略非核心限定特征 — 规避 {patent_number}）"),
                approach: format!(
                    "依据全面覆盖原则，评估是否可完全省略「{target}」中的特定改性层/辅料限定，采用外部封装或物理隔离实现目标功能。"
                ),
                bom_cost_impact: "【待 BOM 核价】有望简化步骤，需评估辅材成本".to_string(),
                performance_impact: "需开展稳定性边界验证确认不引入新失效模式".to_string(),
            },
        ];
    }

    if is_software {
        return vec![
            DesignAroundOption {
                title: format!("方案 A（处理流程与输入重构 — 规避 {patent_number}）"),
                approach: format!(
                    "针对「{target}」改换特征表征维度或数据流顺序，避免与权利要求限定的输入-中间态-输出映射关系形成一一对应。"
                ),
                bom_cost_impact: "主要为研发工时与回归测试成本（硬件 BOM 无新增）".to_string(),
                performance_impact: "需在同测试集上复核准确率、延迟与内存开销".to_string(),
            },
            DesignAroundOption {
                title: format!("方案 B（决策机制替换 — 规避 {patent_number}）"),
                approach: format!(
                    "省略「{target}」中的单一判据/模块，改用不同机理的规则约束、分阶段解耦架构或端云协同执行方式。"
                ),
                bom_cost_impact: "【待算力与部署成本评估】".to_string(),
                performance_impact: "需评估异常边界与可解释性变化".to_string(),
            },
            DesignAroundOption {
                title: format!("方案 C（交互拓扑拆分 — 规避 {patent_number}）"),
                approach: format!(
                    "将权利要求中由同一主体连续执行的「{target}」步骤拆分到不同终端/服务侧，阻断单主体全面覆盖侵权认定。"
                ),
                bom_cost_impact: "涉及接口与通信开销（【待实测评估】）".to_string(),
                performance_impact: "需验证端到端时延与断网容错能力".to_string(),
            },
        ];
    }

    if is_electronic {
        return vec![
            DesignAroundOption {
                title: format!("方案 A（拓扑/器件代换 — 规避 {patent_number}）"),
                approach: format!(
                    "围绕「{target}」替换关键电路拓扑、传感方式或光学耦合路径，消除必要连接关系与功能等同性。"
                ),
                bom_cost_impact: "【待元器件选型询价评估】".to_string(),
                performance_impact: "需复测功耗、噪声裕度与温漂指标".to_string(),
            },
            DesignAroundOption {
                title: format!("方案 B（信号域与调制重构 — 规避 {patent_number}）"),
                approach: format!(
                    "将「{target}」中采用的触发/采样/驱动方式切换为不同物理域（如模拟↔数字、时域↔频域）或异步事件驱动机制。"
                ),
                bom_cost_impact: "【待 MCU/ASIC 资源与 BOM 核算】".to_string(),
                performance_impact: "需验证 EMC 与极端工况鲁棒性".to_string(),
            },
            DesignAroundOption {
                title: format!("方案 C（必要特征省略 — 规避 {patent_number}）"),
                approach: format!(
                    "逐项核对权利要求中「{target}」是否确为必需，若可用软件校准或系统级补偿替代，则直接移除对应硬件单元。"
                ),
                bom_cost_impact: "【待 BOM 核价】可能降低器件数量".to_string(),
                performance_impact: "需实测标定周期与精度补偿边界".to_string(),
            },
        ];
    }

    vec![
        DesignAroundOption {
            title: format!("方案 A（省略必要技术特征 — 规避 {patent_number}）"),
            approach: format!(
                "依据全面覆盖原则，优先评估能否完全去除「{target}」或其限定子部件，改由既有系统级能力直接承担目标功能。"
            ),
            bom_cost_impact: "【待 BOM 询价与工时核算】".to_string(),
            performance_impact: "需实测确认缺失该限定后的功能与可靠性边界".to_string(),
        },
        DesignAroundOption {
            title: format!("方案 B（非等同原理替换 — 规避 {patent_number}）"),
            approach: format!(
                "围绕「{target}」采用完全不同的物理/化学/信息作用原理（避免仅做常规尺寸或参数微调），并同步复核是否落入等同原则。"
            ),
            bom_cost_impact: "【待供应链报价与试制验证】".to_string(),
            performance_impact: "需通过对比测试证明技术手段与效果具有实质差异".to_string(),
        },
        DesignAroundOption {
            title: format!("方案 C（关系重组与参数脱区 — 规避 {patent_number}）"),
            approach: format!(
                "重新划定「{target}」与其他特征间的连接/协同/时序关系，使整体方案脱离该独立权利要求的字面范围与保护区间。"
            ),
            bom_cost_impact: "【待工程变更成本评估】".to_string(),
            performance_impact: "需同步评估专利法第 22/26 条下的自身可专利性空间".to_string(),
        },
    ]
}

/// 对单个在先专利执行 FTO 全面覆盖/等同判定。
pub fn evaluate_patent_fto(patent: &Patent, solution_text: &str) -> FtoHit {
    let legal = if patent.legal_status.trim().is_empty() {
        "有效/状态未知".to_string()
    } else {
        patent.legal_status.clone()
    };

    if is_patent_inactive(&legal) {
        return FtoHit {
            patent_number: patent.patent_number.clone(),
            title: patent.title.clone(),
            legal_status: legal,
            risk_level: "safe_green".to_string(),
            matched_features: vec![],
            equivalent_features: vec![],
            missing_features: vec![],
            rationale: "该对比专利法律状态为已失效/撤回，可自由实施。".to_string(),
            design_arounds: vec![],
        };
    }

    let claim1 = extract_claim_one(&patent.claims);
    let source_text = if claim1.trim().is_empty() {
        format!("{} {}", patent.title, patent.abstract_text)
    } else {
        claim1
    };
    let features = split_atomic_features(&source_text);
    if features.is_empty() {
        return FtoHit {
            patent_number: patent.patent_number.clone(),
            title: patent.title.clone(),
            legal_status: legal,
            risk_level: "safe_green".to_string(),
            matched_features: vec![],
            equivalent_features: vec![],
            missing_features: vec![],
            rationale: "未提取到明确权利要求特征，暂判定低风险（建议人工复核原文）。".to_string(),
            design_arounds: vec![],
        };
    }

    let sol_bg = cjk_bigrams(solution_text);
    let mut matched = Vec::new();
    let mut equivalent = Vec::new();
    let mut missing = Vec::new();

    for feat in &features {
        let ratio = feature_overlap_ratio(feat, &sol_bg);
        if ratio >= 0.65 {
            matched.push(feat.clone());
        } else if ratio >= 0.42 {
            equivalent.push(feat.clone());
        } else {
            missing.push(feat.clone());
        }
    }

    let (risk_level, rationale, design_arounds) = if missing.is_empty() && equivalent.is_empty() {
        (
            "high_red".to_string(),
            format!(
                "全面覆盖风险：我方方案命中该专利全部 {} 项独立权利要求特征。",
                features.len()
            ),
            build_design_around_options(&patent.patent_number, &matched),
        )
    } else if missing.is_empty() && !equivalent.is_empty() {
        let eq_targets = if equivalent.len() == 1 {
            format!("且有 1 项特征（「{}」）", equivalent[0])
        } else {
            format!(
                "且有 {} 项特征（如「{}」）",
                equivalent.len(),
                equivalent[0]
            )
        };
        (
            "warn_yellow".to_string(),
            format!(
                "等同侵权预警：命中 {} 项特征，{}存在手段/功能/效果近似替换风险。",
                matched.len(),
                eq_targets
            ),
            build_design_around_options(&patent.patent_number, &equivalent),
        )
    } else {
        (
            "safe_green".to_string(),
            format!(
                "绿色安全：缺少 {} 项必要技术特征（不构成全面覆盖）。",
                missing.len()
            ),
            vec![],
        )
    };

    FtoHit {
        patent_number: patent.patent_number.clone(),
        title: patent.title.clone(),
        legal_status: legal,
        risk_level,
        matched_features: matched,
        equivalent_features: equivalent,
        missing_features: missing,
        rationale,
        design_arounds,
    }
}

/// 批量扫描项目与本地/检索专利库生成完整 FTO 报告。
pub fn run_batch_fto_scan(
    idea_id: &str,
    idea_desc: &str,
    cards: &[FeatureCard],
    patents: &[Patent],
) -> FtoScanReport {
    let mut solution_buf = String::from(idea_desc);
    for c in cards {
        solution_buf.push('\n');
        solution_buf.push_str(&c.title);
        solution_buf.push(' ');
        solution_buf.push_str(&c.description);
    }

    let mut hits = Vec::with_capacity(patents.len());
    let mut high_risk_count = 0usize;
    let mut warn_count = 0usize;
    let mut safe_count = 0usize;

    for p in patents {
        let hit = evaluate_patent_fto(p, &solution_buf);
        match hit.risk_level.as_str() {
            "high_red" => high_risk_count += 1,
            "warn_yellow" => warn_count += 1,
            _ => safe_count += 1,
        }
        hits.push(hit);
    }

    // 高危置前
    hits.sort_by_key(|h| match h.risk_level.as_str() {
        "high_red" => 0,
        "warn_yellow" => 1,
        _ => 2,
    });

    let scanned_count = hits.len();
    FtoScanReport {
        status: "ok".to_string(),
        idea_id: idea_id.to_string(),
        scanned_count,
        high_risk_count,
        warn_count,
        safe_count,
        hits,
        summary: format!(
            "共扫描 {} 篇同领域专利：红色高危 {} 篇、黄色等同预警 {} 篇、绿色安全 {} 篇。",
            scanned_count, high_risk_count, warn_count, safe_count
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fto_judges_missing_green_full_red_and_inactive_safe() {
        let active_full = Patent {
            patent_number: "CN111111111B".into(),
            title: "双波纹管隔离电磁阀".into(),
            claims: "1. 一种电磁阀，包括电磁驱动线圈；其特征在于：采用双层波纹管组件将流体介质与动铁芯完全隔离。".into(),
            legal_status: "有效授权".into(),
            ..Default::default()
        };
        let active_missing = Patent {
            patent_number: "CN222222222B".into(),
            title: "超声波流量阀".into(),
            claims: "1. 一种流量阀，包括阀体；其特征在于：安装超声波相控阵探头和温度补偿晶体。"
                .into(),
            legal_status: "有效授权".into(),
            ..Default::default()
        };
        let inactive_patent = Patent {
            patent_number: "CN333333333B".into(),
            title: "过期电磁阀".into(),
            claims: "1. 一种电磁阀，包括电磁驱动线圈；其特征在于：采用双层波纹管组件将流体介质与动铁芯完全隔离。".into(),
            legal_status: "已失效（未缴年费）".into(),
            ..Default::default()
        };

        let solution = "本方案为一种电磁阀，包括电磁驱动线圈，并采用双层波纹管组件将流体介质与动铁芯完全隔离。";
        let report = run_batch_fto_scan(
            "idea-fto-1",
            solution,
            &[],
            &[active_full, active_missing, inactive_patent],
        );

        assert_eq!(report.scanned_count, 3);
        assert_eq!(report.high_risk_count, 1);
        assert_eq!(report.safe_count, 2);

        let red = report
            .hits
            .iter()
            .find(|h| h.patent_number == "CN111111111B")
            .expect("red hit");
        assert_eq!(red.risk_level, "high_red");
        assert_eq!(red.design_arounds.len(), 3);

        let missing_safe = report
            .hits
            .iter()
            .find(|h| h.patent_number == "CN222222222B")
            .expect("missing hit");
        assert_eq!(missing_safe.risk_level, "safe_green");

        let expired_safe = report
            .hits
            .iter()
            .find(|h| h.patent_number == "CN333333333B")
            .expect("inactive hit");
        assert_eq!(expired_safe.risk_level, "safe_green");
        assert!(expired_safe.rationale.contains("已失效"));
    }

    #[test]
    fn fto_treats_google_patents_expired_and_withdrawn_variants_as_safe_green() {
        for status in ["Expired", "Withdrawn", "Rejected", "Abandoned", "Lapsed"] {
            assert!(
                is_patent_inactive(status),
                "{status} should be treated as inactive"
            );
            let p = Patent {
                patent_number: format!("US-{status}"),
                title: "电磁阀".into(),
                claims: "1. 一种电磁阀，包括电磁驱动线圈。".into(),
                legal_status: status.into(),
                ..Default::default()
            };
            let hit = evaluate_patent_fto(&p, "一种电磁阀，包括电磁驱动线圈。");
            assert_eq!(hit.risk_level, "safe_green");
        }
    }

    #[test]
    fn design_around_adapts_to_domain_without_mechanical_hardcoding() {
        let chem =
            build_design_around_options("CN990001011A", &["硫化物固态电解质涂层配方".to_string()]);
        let chem_all = chem
            .iter()
            .map(|o| format!("{}{}", o.title, o.approach))
            .collect::<Vec<_>>()
            .join(" ");
        assert!(chem_all.contains("组分") || chem_all.contains("工艺"));
        assert!(
            !chem_all.contains("凸轮-连杆") && !chem_all.contains("刚性直驱"),
            "化学/电池专利绝不可硬套机械连杆方案: {chem_all}"
        );

        let sw = build_design_around_options(
            "CN990001012A",
            &["基于神经网络的特征提取调度算法".to_string()],
        );
        let sw_all = sw
            .iter()
            .map(|o| format!("{}{}", o.title, o.approach))
            .collect::<Vec<_>>()
            .join(" ");
        assert!(sw_all.contains("数据流") || sw_all.contains("单主体"));
        assert!(!sw_all.contains("凸轮-连杆") && !sw_all.contains("磁耦合"));
        assert!(!sw_all.contains("+5%~8%") && !sw_all.contains("+10%~15%"));
    }

    #[test]
    fn multiple_equivalent_features_never_report_safe_green_missing_one() {
        let p = Patent {
            patent_number: "CN990001011A".into(),
            title: "硫化物固态电解质卤化物包覆复合正极材料".into(),
            claims: "1. 一种硫化物固态电解质复合正极材料，其特征在于，包括基体10和设于基体表面的卤化物界面包覆层20，所述硫化物固态电解质涂层配方厚度为5nm。".into(),
            legal_status: "Active".into(),
            ..Default::default()
        };
        let hit = evaluate_patent_fto(
            &p,
            "一种基体与卤化物界面包覆层，硫化物固态电解质涂层配方厚度约5nm，不含任何机械阀或 PID 控制器。",
        );
        assert!(hit.missing_features.is_empty(), "got: {:?}", hit);
        assert!(
            !hit.equivalent_features.is_empty(),
            "expected equivalent features: {:?}",
            hit
        );
        assert_eq!(
            hit.risk_level, "warn_yellow",
            "缺失特征为空且存在等同特征时严禁假绿: {:?}",
            hit
        );
        assert!(
            !hit.rationale.contains("缺少 1 项必要技术特征"),
            "missing 为空时严禁凭空捏造缺少 1 项: {}",
            hit.rationale
        );
        assert!(
            !hit.design_arounds.is_empty(),
            "warn_yellow 应产出领域适配的规避设计方案"
        );
    }
}
