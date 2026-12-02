//! R6a: 递交前表单校验器
//!
//! 输入 CaseInput + 目标系统类型（如 CNIPA 复审网页表单），
//! 输出"递交前检查清单"：每项给通过条件与当前值。
//!
//! 硬约束：不硬编码任何案号/人名/特征词。所有判断基于 CaseInput 数据。

use serde::{Deserialize, Serialize};

use super::case_input::CaseInput;
use super::oa_drift::{self, OaDriftReport};
use crate::db::Database;

/// 目标递交系统类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TargetSystem {
    /// CNIPA 复审网页表单
    CnipaReexam,
    /// CNIPA 一通答复网页表单
    CnipaFirstOfficeAction,
}

/// 单项检查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreCheckItem {
    /// 检查项名称
    pub name: String,
    /// 通过条件描述
    pub pass_condition: String,
    /// 当前值（字符串化）
    pub current_value: String,
    /// 是否通过
    pub passed: bool,
    /// 未通过时的修复建议
    pub fix_hint: Option<String>,
    /// 严重级别（如 `"blocking_error"`，可选）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
}

/// 完整检查清单
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreSubmissionChecklist {
    /// 目标系统
    pub target: TargetSystem,
    /// 检查项列表
    pub items: Vec<PreCheckItem>,
    /// 总体是否通过
    pub all_passed: bool,
}

/// 运行递交前检查，返回完整清单
pub fn run_pre_submission_check(input: &CaseInput, target: TargetSystem) -> PreSubmissionChecklist {
    run_pre_submission_check_with_drift(input, target, None, None)
}

/// 结合多轮 OA 禁止反言报告（`OaDriftReport`）与拟提交答复草稿运行递交前检查
pub fn run_pre_submission_check_with_drift(
    input: &CaseInput,
    target: TargetSystem,
    response_draft: Option<&str>,
    drift_report: Option<&OaDriftReport>,
) -> PreSubmissionChecklist {
    // 1-5 为通用检查项，顺序即清单展示顺序
    let mut items = vec![
        check_applicant_type(input),
        check_address_dedup(input),
        check_oa_date(input),
        check_opinion_text(input),
        check_attachment_list(input),
    ];

    // CNIPA 复审额外检查
    if matches!(target, TargetSystem::CnipaReexam) {
        items.push(check_reexam_fee(input));
    }

    // 7. 跨轮次禁止反言与历史口径一致性红线校验（Batch 15）
    if let Some(report) = drift_report {
        if report.total_rounds > 0 && !report.consistency_redlines.is_empty() {
            let fallback_draft;
            let draft_text = match response_draft.map(str::trim).filter(|s| !s.is_empty()) {
                Some(d) => d,
                None => {
                    fallback_draft = format!(
                        "{}\n{}",
                        input.legacy_discussion.as_deref().unwrap_or(""),
                        input.claims_under_review
                    );
                    fallback_draft.as_str()
                }
            };
            items.push(check_estoppel_consistency(draft_text, report));
        }
    }

    let all_passed = items.iter().all(|item| item.passed);

    PreSubmissionChecklist {
        target,
        items,
        all_passed,
    }
}

/// 从数据库读取 `oa_rounds` 历史记录并运行含禁止反言红线校验的递交前检查
pub fn run_pre_submission_check_for_case(
    db: &Database,
    input: &CaseInput,
    target: TargetSystem,
    case_id: Option<&str>,
    response_draft: Option<&str>,
) -> PreSubmissionChecklist {
    let resolved_case_id = case_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(input.case_meta.application_number.as_str());
    let drift_report = if resolved_case_id.trim().is_empty() {
        None
    } else {
        oa_drift::analyze_case_drift(db, resolved_case_id).ok()
    };
    run_pre_submission_check_with_drift(input, target, response_draft, drift_report.as_ref())
}

/// 核查拟提交答复草稿是否与前轮 `oa_drift` 禁止反言/自认承诺相矛盾
pub fn check_estoppel_consistency(
    response_draft: &str,
    drift_report: &OaDriftReport,
) -> PreCheckItem {
    if drift_report.consistency_redlines.is_empty() {
        return PreCheckItem {
            name: "禁止反言与跨轮次一致性红线".to_string(),
            pass_condition: "本轮答复草稿不得推翻前轮自认、已承诺限缩或核心区别特征口径"
                .to_string(),
            current_value: "无历史禁止反言红线".to_string(),
            passed: true,
            fix_hint: None,
            severity: None,
        };
    }

    let conflicts = oa_drift::detect_estoppel_conflicts(response_draft, drift_report);
    if conflicts.is_empty() {
        return PreCheckItem {
            name: "禁止反言与跨轮次一致性红线".to_string(),
            pass_condition: "本轮答复草稿不得推翻前轮自认、已承诺限缩或核心区别特征口径"
                .to_string(),
            current_value: format!(
                "已核验 {} 条前轮红线，未检出口径矛盾",
                drift_report.consistency_redlines.len()
            ),
            passed: true,
            fix_hint: None,
            severity: None,
        };
    }

    let summary_list: Vec<String> = conflicts
        .iter()
        .map(|c| {
            format!(
                "[{}·第{}轮] 冲突片段「{}」",
                c.redline_id, c.source_round, c.draft_excerpt
            )
        })
        .collect();
    let hints: Vec<String> = conflicts.iter().map(|c| c.reason.clone()).collect();

    PreCheckItem {
        name: "禁止反言与跨轮次一致性红线".to_string(),
        pass_condition: "本轮答复草稿不得推翻前轮自认、已承诺限缩或核心区别特征口径".to_string(),
        current_value: format!(
            "阻断错误：检出 {} 处矛盾（{}）",
            conflicts.len(),
            summary_list.join("；")
        ),
        passed: false,
        fix_hint: Some(format!("禁止反言阻断建议：{}", hints.join("；"))),
        severity: Some("blocking_error".to_string()),
    }
}

/// 检查1：申请人类型/证件类型
///
/// 通过条件：legacy_analysis 或 legacy_discussion 中包含"申请人类型"且非空，
/// 或 CaseMeta.applicant 非空（至少有申请人姓名）。
fn check_applicant_type(input: &CaseInput) -> PreCheckItem {
    let applicant = &input.case_meta.applicant;

    // 从 legacy_analysis 或 legacy_discussion 中提取申请人类型
    let legacy = format!(
        "{} {}",
        input.legacy_analysis.as_deref().unwrap_or(""),
        input.legacy_discussion.as_deref().unwrap_or("")
    );

    let has_type = legacy.contains("申请人类型")
        || legacy.contains("个人")
        || legacy.contains("企业")
        || legacy.contains("事业单位")
        || legacy.contains("社会团体");

    let has_id_type = legacy.contains("证件类型")
        || legacy.contains("身份证")
        || legacy.contains("统一社会信用代码")
        || legacy.contains("组织机构代码");

    let passed = !applicant.is_empty() && (has_type || has_id_type);

    let current_value = if applicant.is_empty() {
        "申请人姓名缺失".to_string()
    } else if !has_type && !has_id_type {
        format!("姓名={}(类型/证件类型缺失)", applicant)
    } else {
        format!(
            "姓名={}({})",
            applicant,
            if has_type {
                "类型已填"
            } else {
                "证件类型已填"
            }
        )
    };

    PreCheckItem {
        name: "申请人类型/证件类型".to_string(),
        pass_condition: "申请人姓名非空且包含申请人类型或证件类型信息".to_string(),
        current_value,
        passed,
        fix_hint: if passed {
            None
        } else if applicant.is_empty() {
            Some("请填写申请人姓名".to_string())
        } else {
            Some("请在 legacy_analysis 或 legacy_discussion 中补充申请人类型(个人/企业/事业单位)和证件类型(身份证/统一社会信用代码)".to_string())
        },
        severity: None,
    }
}

/// 检查2：地址省市重复
///
/// 通过条件：地址中不出现"XX省XX市XX省"或"XX市XX市"等重复模式。
/// 地址仅从 legacy_analysis / legacy_discussion 中的显式地址字段提取，
/// 避免把正文中的"节省...市场...省略"等普通用语误判为地址重影。
fn check_address_dedup(input: &CaseInput) -> PreCheckItem {
    let legacy = format!(
        "{}\n{}",
        input.legacy_analysis.as_deref().unwrap_or(""),
        input.legacy_discussion.as_deref().unwrap_or("")
    );

    let segments = extract_address_segments(&legacy);
    let has_dup = detect_address_duplication(&legacy);

    let current_value = if segments.is_empty() {
        "无地址信息".to_string()
    } else if has_dup {
        "地址含省市重复".to_string()
    } else {
        "地址无重复".to_string()
    };

    PreCheckItem {
        name: "地址省市去重".to_string(),
        pass_condition: "地址中不出现省市重复(如'XX省XX市XX省'或'XX市XX市')".to_string(),
        current_value,
        passed: !has_dup,
        fix_hint: if has_dup {
            Some("请去除地址中的重复省市字段".to_string())
        } else {
            None
        },
        severity: None,
    }
}

/// 仅从显式地址标签字段提取待检查的地址片段
fn extract_address_segments(text: &str) -> Vec<&str> {
    const ADDRESS_LABELS: &[&str] = &[
        "通讯地址",
        "联系地址",
        "邮寄地址",
        "申请人地址",
        "地址",
        "住址",
        "住所",
        "居所",
    ];
    let mut segments = Vec::new();
    let mut cursor = 0;

    while let Some(rest) = text.get(cursor..) {
        let mut earliest: Option<(usize, usize)> = None;
        for label in ADDRESS_LABELS {
            if let Some(pos) = rest.find(label) {
                let abs = cursor + pos;
                let after = abs + label.len();
                let is_better = match earliest {
                    None => true,
                    Some((best_abs, _)) => abs < best_abs,
                };
                if is_better {
                    earliest = Some((abs, after));
                }
            }
        }

        let Some((_abs, after_label)) = earliest else {
            break;
        };
        let tail = text.get(after_label..).unwrap_or("");
        let trimmed = tail.trim_start_matches([' ', '\t']);
        let colon_len = if trimmed.starts_with('：') {
            '：'.len_utf8()
        } else if trimmed.starts_with(':') {
            1
        } else {
            cursor = after_label;
            continue;
        };

        let ws_len = tail.len().saturating_sub(trimmed.len());
        let val_start = after_label + ws_len + colon_len;
        let val_tail = text.get(val_start..).unwrap_or("");
        let end_rel = val_tail
            .find(['\n', '\r', '。', '；', ';'])
            .unwrap_or(val_tail.len());
        let seg = val_tail.get(..end_rel).unwrap_or("").trim();
        if !seg.is_empty() {
            segments.push(seg);
        }
        cursor = val_start + end_rel;
    }

    segments
}

/// 检测单个地址片段中的省市重复
fn has_duplication_in_address_segment(segment: &str) -> bool {
    let province_positions: Vec<usize> = segment.match_indices('省').map(|(i, _)| i).collect();
    let city_positions: Vec<usize> = segment.match_indices('市').map(|(i, _)| i).collect();

    if province_positions.len() >= 2 {
        for pair in province_positions.windows(2) {
            if let Some(between) = segment.get(pair[0]..pair[1]) {
                let char_dist = between.chars().count();
                if between.contains('市') || char_dist < 10 {
                    return true;
                }
            }
        }
    }

    if city_positions.len() >= 2 {
        for pair in city_positions.windows(2) {
            if let Some(between) = segment.get(pair[0]..pair[1]) {
                if between.chars().count() < 12 {
                    return true;
                }
            }
        }
    }

    false
}

/// 检测地址中省市重复（仅检查显式地址字段，绝不误扫分析/讨论正文）
fn detect_address_duplication(text: &str) -> bool {
    extract_address_segments(text)
        .into_iter()
        .any(has_duplication_in_address_segment)
}

/// 检查3：驳回决定发文日
fn check_oa_date(input: &CaseInput) -> PreCheckItem {
    let date = &input.case_meta.oa_date;
    let passed = date.is_some();

    PreCheckItem {
        name: "驳回决定发文日".to_string(),
        pass_condition: "oa_date 非空".to_string(),
        current_value: date.clone().unwrap_or_else(|| "缺失".to_string()),
        passed,
        fix_hint: if passed {
            None
        } else {
            Some("请填写驳回决定发文日".to_string())
        },
        severity: None,
    }
}

/// 检查4：意见书正文非空
///
/// 通过条件：claims_under_review 或 oa_full_text 非空（至少有内容可写答复）
fn check_opinion_text(input: &CaseInput) -> PreCheckItem {
    let has_content = !input.claims_under_review.is_empty() || !input.oa_full_text.is_empty();

    let current_value = if input.claims_under_review.is_empty() {
        if input.oa_full_text.is_empty() {
            "权利要求和OA全文均为空".to_string()
        } else {
            "权利要求为空(有OA全文)".to_string()
        }
    } else {
        format!("权利要求{}字符", input.claims_under_review.len())
    };

    PreCheckItem {
        name: "意见书正文非空".to_string(),
        pass_condition: "claims_under_review 或 oa_full_text 至少一个非空".to_string(),
        current_value,
        passed: has_content,
        fix_hint: if has_content {
            None
        } else {
            Some("请填写权利要求或OA全文".to_string())
        },
        severity: None,
    }
}

/// 检查5：附件清单
///
/// 通过条件：reference_documents 非空（至少有对比文件作为附件）
fn check_attachment_list(input: &CaseInput) -> PreCheckItem {
    let count = input.reference_documents.len();
    let passed = count > 0;

    PreCheckItem {
        name: "附件清单".to_string(),
        pass_condition: "reference_documents 至少1条(对比文件作为附件)".to_string(),
        current_value: format!("{}个对比文件", count),
        passed,
        fix_hint: if passed {
            None
        } else {
            Some("请添加至少1个对比文件".to_string())
        },
        severity: None,
    }
}

/// 检查6（CNIPA复审专用）：复审费缴纳信息
fn check_reexam_fee(input: &CaseInput) -> PreCheckItem {
    let legacy = format!(
        "{} {}",
        input.legacy_analysis.as_deref().unwrap_or(""),
        input.legacy_discussion.as_deref().unwrap_or("")
    );

    let has_fee_info = legacy.contains("复审费")
        || legacy.contains("恢复费")
        || legacy.contains("已缴纳")
        || legacy.contains("缴费");

    PreCheckItem {
        name: "复审费缴纳".to_string(),
        pass_condition: "legacy_analysis 或 legacy_discussion 含复审费缴纳信息".to_string(),
        current_value: if has_fee_info {
            "已提供缴费信息".to_string()
        } else {
            "未提供缴费信息".to_string()
        },
        passed: has_fee_info,
        fix_hint: if has_fee_info {
            None
        } else {
            Some("请在 legacy_analysis 中补充复审费缴纳信息".to_string())
        },
        severity: None,
    }
}

/// 将检查清单格式化为可读文本
pub fn format_checklist(checklist: &PreSubmissionChecklist) -> String {
    let mut text = String::new();
    let target_name = match checklist.target {
        TargetSystem::CnipaReexam => "CNIPA复审网页表单",
        TargetSystem::CnipaFirstOfficeAction => "CNIPA一通答复网页表单",
    };

    text.push_str(&format!("递交前检查清单（目标：{}）\n", target_name));
    text.push_str(&format!(
        "总体：{}\n\n",
        if checklist.all_passed {
            "✓ 全部通过"
        } else {
            "✗ 存在未通过项"
        }
    ));

    for (i, item) in checklist.items.iter().enumerate() {
        let status = if item.passed {
            "✓"
        } else if item.severity.as_deref() == Some("blocking_error") {
            "⛔ 阻断错误"
        } else {
            "✗"
        };
        text.push_str(&format!("{}. {} [{}]\n", i + 1, item.name, status));
        text.push_str(&format!("   通过条件：{}\n", item.pass_condition));
        text.push_str(&format!("   当前值：{}\n", item.current_value));
        if let Some(hint) = &item.fix_hint {
            text.push_str(&format!("   修复建议：{}\n", hint));
        }
        text.push('\n');
    }

    text
}

#[cfg(test)]
mod tests {
    use super::super::case_input::{CaseMeta, ReferenceDocument};
    use super::*;

    fn make_base_input() -> CaseInput {
        CaseInput {
            case_meta: CaseMeta {
                application_number: "TEST".to_string(),
                applicant: "测试申请人".to_string(),
                invention_title: "测试发明".to_string(),
                oa_date: Some("2026-07-10".to_string()),
                oa_type: "reject_review".to_string(),
                claim_basis_date: None,
                claim_basis_text: None,
            },
            oa_full_text: "OA正文".to_string(),
            reference_documents: vec![ReferenceDocument {
                label: "D1".to_string(),
                publication_number: "CN123456789A".to_string(),
                full_text: "D1原文".to_string(),
                extraction_method: None,
                page_count: None,
                technical_field: None,
            }],
            claims_under_review: "权利要求1".to_string(),
            spec_effect_statements: vec![],
            spec_full_text: None,
            legacy_analysis: None,
            legacy_discussion: None,
            custom_stopwords: vec![],
        }
    }

    #[test]
    fn all_pass_for_complete_input() {
        let mut input = make_base_input();
        input.legacy_analysis =
            Some("申请人类型：企业。证件类型：统一社会信用代码。复审费已缴纳。".to_string());
        let checklist = run_pre_submission_check(&input, TargetSystem::CnipaReexam);
        assert!(
            checklist.all_passed,
            "Failed items: {:?}",
            checklist
                .items
                .iter()
                .filter(|i| !i.passed)
                .collect::<Vec<_>>()
        );
    }

    // JY9060015: 地址重复必须被预检命中
    #[test]
    fn jy9060015_address_duplication_detected() {
        let mut input = make_base_input();
        input.case_meta.application_number = "JY9060015".to_string();
        // 地址含省市重复："广东省深圳市广东省"
        input.legacy_analysis = Some(
            "申请人类型：个人。证件类型：身份证。地址：广东省深圳市广东省广州市天河区。复审费已缴纳。".to_string()
        );
        let checklist = run_pre_submission_check(&input, TargetSystem::CnipaReexam);
        let addr_check = checklist
            .items
            .iter()
            .find(|i| i.name == "地址省市去重")
            .expect("地址检查项应存在");
        assert!(
            !addr_check.passed,
            "JY9060015 地址含省市重复，必须被预检命中"
        );
        assert!(addr_check.fix_hint.is_some(), "应提供修复建议");
    }

    // JY9060018: 申请人类型缺失必须被预检命中
    #[test]
    fn jy9060018_applicant_type_missing_detected() {
        let mut input = make_base_input();
        input.case_meta.application_number = "JY9060018".to_string();
        // 有申请人姓名但无类型/证件类型信息
        input.legacy_analysis = Some("地址：北京市海淀区。复审费已缴纳。".to_string());
        let checklist = run_pre_submission_check(&input, TargetSystem::CnipaReexam);
        let type_check = checklist
            .items
            .iter()
            .find(|i| i.name == "申请人类型/证件类型")
            .expect("申请人类型检查项应存在");
        assert!(
            !type_check.passed,
            "JY9060018 申请人类型缺失，必须被预检命中"
        );
        assert!(type_check.fix_hint.is_some(), "应提供修复建议");
    }

    #[test]
    fn empty_oa_date_detected() {
        let mut input = make_base_input();
        input.case_meta.oa_date = None;
        let checklist = run_pre_submission_check(&input, TargetSystem::CnipaReexam);
        let date_check = checklist
            .items
            .iter()
            .find(|i| i.name == "驳回决定发文日")
            .expect("发文日检查项应存在");
        assert!(!date_check.passed);
    }

    #[test]
    fn empty_attachments_detected() {
        let mut input = make_base_input();
        input.reference_documents = vec![];
        let checklist = run_pre_submission_check(&input, TargetSystem::CnipaReexam);
        let attach_check = checklist
            .items
            .iter()
            .find(|i| i.name == "附件清单")
            .expect("附件清单检查项应存在");
        assert!(!attach_check.passed);
    }

    #[test]
    fn format_checklist_readable() {
        let input = make_base_input();
        let checklist = run_pre_submission_check(&input, TargetSystem::CnipaReexam);
        let text = format_checklist(&checklist);
        assert!(text.contains("递交前检查清单"));
        assert!(text.contains("CNIPA复审网页表单"));
        // 不硬编码案号
        assert!(!text.contains("JY9060015"));
        assert!(!text.contains("JY9060018"));
    }

    #[test]
    fn no_hardcoded_case_numbers_in_check() {
        // 校验：检查模块本身不硬编码任何案号
        let input = make_base_input();
        let checklist = run_pre_submission_check(&input, TargetSystem::CnipaReexam);
        let text = format_checklist(&checklist);
        // 案号 TEST 不应出现在检查项名称或通过条件中
        for item in &checklist.items {
            assert!(!item.name.contains("TEST"), "检查项名称不应硬编码案号");
            assert!(
                !item.pass_condition.contains("TEST"),
                "通过条件不应硬编码案号"
            );
        }
        let _ = text; // suppress unused warning
    }

    #[test]
    fn estoppel_redline_contradiction_blocks_pre_submission_check() {
        let db = Database::init(":memory:").expect("init db");
        let case_id = "CASE-PRECHECK-ESTOPPEL-01";
        let round1 = crate::db::oa::OaRound {
            id: "round-pre-1".to_string(),
            patent_id: case_id.to_string(),
            round_number: 1,
            round_type: "first_rejection".to_string(),
            oa_date: Some("2026-01-15".to_string()),
            oa_text: Some("一审：权利要求1相对于D1（CN100000001A）不具备创造性。".to_string()),
            response_date: Some("2026-03-01".to_string()),
            response_text: Some(
                "一审答复：申请人承认D1公开了行星齿轮架。我们将权利要求1修改为增加双列圆锥滚子轴承预紧力限定。"
                    .to_string(),
            ),
            result: Some("partially_accepted".to_string()),
            result_date: None,
            strategy_used: None,
            quality_score: None,
            notes: None,
            created_at: "2026-01-15T00:00:00Z".to_string(),
            updated_at: "2026-03-01T00:00:00Z".to_string(),
        };
        db.save_oa_round(&round1).expect("save oa round");

        let mut input = make_base_input();
        input.case_meta.application_number = case_id.to_string();
        input.legacy_analysis =
            Some("申请人类型：企业。证件类型：统一社会信用代码。复审费已缴纳。".to_string());

        // 1) 新答复草稿推翻前轮自认并删除已承诺限定 -> 必须阻断
        let bad_draft =
            "二审答复：经核查，D1并未公开行星齿轮架，同时现删除双列圆锥滚子轴承预紧力限定。";
        let blocked = run_pre_submission_check_for_case(
            &db,
            &input,
            TargetSystem::CnipaReexam,
            Some(case_id),
            Some(bad_draft),
        );
        assert!(
            !blocked.all_passed,
            "存在禁止反言矛盾时 all_passed 必须为 false: {:?}",
            blocked.items
        );
        let estoppel_item = blocked
            .items
            .iter()
            .find(|i| i.name == "禁止反言与跨轮次一致性红线")
            .expect("estoppel check item must be present");
        assert!(!estoppel_item.passed);
        assert_eq!(estoppel_item.severity.as_deref(), Some("blocking_error"));
        assert!(estoppel_item.fix_hint.is_some());

        // 2) 一致性答复草稿 -> 全部通过
        let good_draft = "二审答复：虽然D1公开了行星齿轮架，但D1和D3均未公开双列圆锥滚子轴承预紧力限定所产生的抗偏载效果。";
        let passed = run_pre_submission_check_for_case(
            &db,
            &input,
            TargetSystem::CnipaReexam,
            Some(case_id),
            Some(good_draft),
        );
        assert!(
            passed.all_passed,
            "一致性答复应通过预检: {:?}",
            passed.items
        );
    }

    #[test]
    fn detect_address_duplication_ignores_non_address_prose() {
        let mut input = make_base_input();
        input.legacy_analysis = Some(
            "申请人类型：企业。证件类型：统一社会信用代码。地址：广东省深圳市南山区科技园。\n\
             技术分析：本方案可节省能耗，在市场竞争中省略中间环节，市场上同类产品上市周期较长。\n\
             复审费已缴纳。"
                .to_string(),
        );
        let checklist = run_pre_submission_check(&input, TargetSystem::CnipaReexam);
        let addr_check = checklist
            .items
            .iter()
            .find(|i| i.name == "地址省市去重")
            .expect("地址检查项应存在");
        assert!(
            addr_check.passed,
            "非地址正文中的「节省…市场…省略」「市场上…上市」不得误报地址重复: {:?}",
            addr_check
        );

        let mut dup_city = make_base_input();
        dup_city.legacy_analysis = Some(
            "申请人类型：企业。证件类型：统一社会信用代码。地址：北京市北京市海淀区。复审费已缴纳。"
                .to_string(),
        );
        let dup_checklist = run_pre_submission_check(&dup_city, TargetSystem::CnipaReexam);
        let dup_item = dup_checklist
            .items
            .iter()
            .find(|i| i.name == "地址省市去重")
            .expect("地址检查项应存在");
        assert!(!dup_item.passed, "真实重复「北京市北京市」必须被拦截");
    }
}
