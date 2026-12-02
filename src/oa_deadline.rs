//! OA 答复期限计算 —— 单一数据源 / Single source of truth
//!
//! 7 种 oa_type 全覆盖，abnormal 走 15 个工作日。
//! 电子送达按《专利法实施细则》第四条第三款：送达日 = 发文日，不加 15 天邮路推定。
//!
//! 两个模板（office_action_response.html / index.html）通过 `/api/oa/deadline-table`
//! + `static/oa-deadline.js` 引用本模块，不再各自手写三元式。

use axum::Json;
use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

/// 期限类型：自然月 or 工作日
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", content = "value")]
pub enum DeadlineSpec {
    /// 自然月数（如 first_exam=4, second_rejection=2, reject_review=3 ...）
    Months(u32),
    /// 工作日数（如 abnormal=15）
    WorkDays(u32),
}

/// 期限计算结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadlineResult {
    /// 发文日
    pub dispatch_date: String,
    /// 送达日（= 发文日，电子送达不加邮路推定）
    pub service_date: String,
    /// 届满日（截止日）
    pub deadline: String,
    /// 剩余天数（负数 = 已逾期）
    pub days_left: i64,
    /// 总天数（发文日到届满日）
    pub total_days: i64,
    /// 是否临近法定期限（≤7 天）
    pub is_urgent: bool,
    /// 期限类型描述
    pub spec: DeadlineSpec,
    /// #99: oa_type 是否被识别为合法值
    pub recognized: bool,
    /// #99: 未识别时的告警信息
    pub warning: Option<String>,
}

/// 期限表 —— 唯一数据源 / single source of truth
///
/// | oa_type | 月数/工作日 | 法律依据 |
/// |---|---|---|
/// | first_exam | 4 个月 | 一审通知书 |
/// | second_rejection | 2 个月 | 二审驳回 |
/// | reject_review | 3 个月 | 复审请求 |
/// | reexamination_request | 3 个月 | 专利法第41条 |
/// | reexamination_decision | 3 个月 | 对复审决定不服 |
/// | admin_lawsuit | 3 个月 | 收到通知日起3个月内起诉 |
/// | abnormal | 15 工作日 | 非正常申请通知书 |
/// 合法 oa_type 列表 —— 单一事实源 / single source of truth.
/// `deadline_table` 和 `deadline_spec` 共用此常量，禁止在别处再写一份字面量。
pub const VALID_OA_TYPES: &[&str] = &[
    "first_exam",
    "second_rejection",
    "reject_review",
    "reexamination_request",
    "reexamination_decision",
    "admin_lawsuit",
    "abnormal",
];

/// 判断 oa_type 是否为合法值
pub fn is_valid_oa_type(oa_type: &str) -> bool {
    VALID_OA_TYPES.contains(&oa_type)
}

pub fn deadline_spec(oa_type: &str) -> DeadlineSpec {
    match oa_type {
        "first_exam" => DeadlineSpec::Months(4),
        "second_rejection" => DeadlineSpec::Months(2),
        "reject_review" => DeadlineSpec::Months(3),
        "reexamination_request" => DeadlineSpec::Months(3),
        "reexamination_decision" => DeadlineSpec::Months(3),
        "admin_lawsuit" => DeadlineSpec::Months(3),
        "abnormal" => DeadlineSpec::WorkDays(15),
        // #99: unknown type — use the SHORTEST valid period (2 months) as
        // conservative fallback, not the longest (4 months).  A deadline that
        // is too late is more dangerous than one that is too early.
        _ => DeadlineSpec::Months(2),
    }
}

/// 计算工作日后的日期（跳过周六周日）
fn add_work_days(start: NaiveDate, days: u32) -> NaiveDate {
    let mut current = start;
    let mut added = 0u32;
    while added < days {
        let Some(next) = current.checked_add_signed(Duration::days(1)) else {
            break;
        };
        current = next;
        let wd = current.weekday();
        if wd != Weekday::Sat && wd != Weekday::Sun {
            added += 1;
        }
    }
    current
}

/// 计算期限
///
/// `dispatch_date` = 发文日（ISO 格式 `YYYY-MM-DD`）
/// 送达日 = 发文日（电子送达，细则第四条第三款）
pub fn compute_deadline(oa_type: &str, dispatch_date: NaiveDate) -> DeadlineResult {
    let spec = deadline_spec(oa_type);
    let recognized = is_valid_oa_type(oa_type);
    let warning = if recognized {
        None
    } else {
        Some(format!(
            "unknown oa_type '{}', using conservative default (shortest period)",
            oa_type
        ))
    };

    let deadline = match spec {
        DeadlineSpec::Months(m) => {
            // chrono 的 with_month 溢出会自动滚到下月，需手动处理月末
            let mut d = dispatch_date;
            let total_months = d.year() as i64 * 12 + (d.month() as i64 - 1) + m as i64;
            let year_i64 = total_months.div_euclid(12);
            let month = (total_months.rem_euclid(12) + 1) as u32;
            let day = d.day();
            if let Ok(year) = i32::try_from(year_i64) {
                // 月末溢出：如 1/31 + 1 月 = 2/28（或 2/29）
                let next_month_first = if month < 12 {
                    NaiveDate::from_ymd_opt(year, month + 1, 1)
                } else {
                    year.checked_add(1)
                        .and_then(|next_y| NaiveDate::from_ymd_opt(next_y, 1, 1))
                };
                if let Some(actual_day) = next_month_first
                    .and_then(|next_first| next_first.checked_sub_signed(Duration::days(1)))
                    .map(|last_day_of_month| day.min(last_day_of_month.day()))
                {
                    d = NaiveDate::from_ymd_opt(year, month, actual_day).unwrap_or(dispatch_date);
                }
            }
            d
        }
        DeadlineSpec::WorkDays(wd) => add_work_days(dispatch_date, wd),
    };

    let now = Local::now().date_naive();
    let days_left = (deadline - now).num_days();
    let total_days = (deadline - dispatch_date).num_days();
    let is_urgent = days_left <= 7;

    DeadlineResult {
        dispatch_date: dispatch_date.to_string(),
        service_date: dispatch_date.to_string(), // 电子送达：送达日 = 发文日
        deadline: deadline.to_string(),
        days_left,
        total_days,
        is_urgent,
        spec,
        recognized,
        warning,
    }
}

/// API: `GET /api/oa/deadline-table` —— 返回期限表 JSON
pub async fn deadline_table() -> Json<serde_json::Value> {
    // #99: build from the same single source of truth as deadline_spec.
    let mut table = serde_json::Map::new();
    for &oa_type in VALID_OA_TYPES {
        let spec = deadline_spec(oa_type);
        let entry = match spec {
            DeadlineSpec::Months(m) => serde_json::json!({"kind": "Months", "value": m}),
            DeadlineSpec::WorkDays(d) => serde_json::json!({"kind": "WorkDays", "value": d}),
        };
        table.insert(oa_type.to_string(), entry);
    }
    Json(serde_json::json!({
        "deadline_table": serde_json::Value::Object(table),
        "valid_types": VALID_OA_TYPES,
    }))
}

/// API: `GET /api/oa/compute-deadline?oa_type=...&date=YYYY-MM-DD`
pub async fn compute_deadline_api(
    axum::extract::Query(params): axum::extract::Query<ComputeDeadlineParams>,
) -> Json<serde_json::Value> {
    let date = match NaiveDate::parse_from_str(&params.date, "%Y-%m-%d") {
        Ok(d) => d,
        Err(_) => {
            return Json(serde_json::json!({
                "error": "Invalid date format, expected YYYY-MM-DD"
            }))
        }
    };
    let result = compute_deadline(&params.oa_type, date);
    Json(serde_json::json!(result))
}

#[derive(Debug, Deserialize)]
pub struct ComputeDeadlineParams {
    pub oa_type: String,
    pub date: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    // === 7 种 oa_type 逐个断言 ===

    #[test]
    fn test_first_exam_4_months() {
        let r = compute_deadline("first_exam", NaiveDate::from_ymd_opt(2026, 1, 15).unwrap());
        assert_eq!(r.deadline, "2026-05-15");
        assert_eq!(r.spec, DeadlineSpec::Months(4));
    }

    #[test]
    fn test_second_rejection_2_months() {
        let r = compute_deadline(
            "second_rejection",
            NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
        );
        assert_eq!(r.deadline, "2026-03-15");
        assert_eq!(r.spec, DeadlineSpec::Months(2));
    }

    #[test]
    fn test_reject_review_3_months() {
        let r = compute_deadline(
            "reject_review",
            NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
        );
        assert_eq!(r.deadline, "2026-04-15");
        assert_eq!(r.spec, DeadlineSpec::Months(3));
    }

    #[test]
    fn test_reexamination_request_3_months() {
        // 回归断言：reexamination_request 必须 = 发文日 + 3 个月
        // 本 bug 的核心：之前落到 else=4，显示 2026/11/10 而非 2026/10/10
        let r = compute_deadline(
            "reexamination_request",
            NaiveDate::from_ymd_opt(2026, 7, 10).unwrap(),
        );
        assert_eq!(r.deadline, "2026-10-10");
        assert_eq!(r.spec, DeadlineSpec::Months(3));
    }

    #[test]
    fn test_reexamination_decision_3_months() {
        let r = compute_deadline(
            "reexamination_decision",
            NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
        );
        assert_eq!(r.deadline, "2026-04-15");
        assert_eq!(r.spec, DeadlineSpec::Months(3));
    }

    #[test]
    fn test_admin_lawsuit_3_months() {
        let r = compute_deadline(
            "admin_lawsuit",
            NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
        );
        assert_eq!(r.deadline, "2026-04-15");
        assert_eq!(r.spec, DeadlineSpec::Months(3));
    }

    #[test]
    fn test_abnormal_15_working_days() {
        // 周五发文 → 15 工作日跨 3 个周末 = 21 自然日
        // 2026-01-02 是周五
        let r = compute_deadline("abnormal", NaiveDate::from_ymd_opt(2026, 1, 2).unwrap());
        // 15 工作日：1/5(Mon)...1/9(Fri)=5, 1/12...1/16=5, 1/19...1/23=5 → 1/23
        assert_eq!(r.deadline, "2026-01-23");
        assert_eq!(r.spec, DeadlineSpec::WorkDays(15));
    }

    // === 边界情况 ===

    #[test]
    fn test_month_overflow_jan31_plus_3_months() {
        // 1/31 + 3 月 = 4/30（不是 5/1）
        let r = compute_deadline(
            "reject_review",
            NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
        );
        assert_eq!(r.deadline, "2026-04-30");
    }

    #[test]
    fn test_leap_year_feb29_plus_3_months() {
        // 2024 是闰年，2/29 + 3 月 = 5/29
        let r = compute_deadline(
            "reject_review",
            NaiveDate::from_ymd_opt(2024, 2, 29).unwrap(),
        );
        assert_eq!(r.deadline, "2024-05-29");
    }

    #[test]
    fn test_non_leap_year_feb28_plus_3_months() {
        // 2026 非闰年，2/28 + 3 月 = 5/28
        let r = compute_deadline(
            "reject_review",
            NaiveDate::from_ymd_opt(2026, 2, 28).unwrap(),
        );
        assert_eq!(r.deadline, "2026-05-28");
    }

    #[test]
    fn test_15_work_days_crosses_weekend() {
        // 周一发文 → 次日起 15 工作日（当日不计入，民法总则第201条）
        // 2026-01-05 是周一，1/6(Tue)=1st...1/9(Fri)=4th, 1/12=5th...1/16=9th,
        // 1/19=10th...1/23=14th, 1/26(Mon)=15th
        let r = compute_deadline("abnormal", NaiveDate::from_ymd_opt(2026, 1, 5).unwrap());
        assert_eq!(r.deadline, "2026-01-26");
    }

    #[test]
    fn test_service_date_equals_dispatch_date() {
        // 电子送达：送达日 = 发文日，不加 15 天邮路推定
        let r = compute_deadline(
            "reexamination_request",
            NaiveDate::from_ymd_opt(2026, 7, 10).unwrap(),
        );
        assert_eq!(r.service_date, r.dispatch_date);
    }

    #[test]
    fn test_is_urgent_when_leq_7_days() {
        // 用今天 + 5 天作为发文日，届满日 = +3 月，剩余 >> 7，不紧急
        // 用今天 - 2 月 + 5 天，剩余 ≈ 5 天，紧急
        let now = Local::now().date_naive();
        let dispatch = now - Duration::days(85); // ~2 月 25 天前发文
        let r = compute_deadline("reject_review", dispatch);
        // 3 个月 ≈ 90 天，85 天前发文 → 剩余 ≈ 5 天 → 紧急
        assert!(r.is_urgent || r.days_left <= 0); // 容忍边界
    }

    #[test]
    fn test_unknown_type_marked_unrecognized() {
        // #99: unknown type must be marked as unrecognized with a warning.
        // The fallback period is the SHORTEST valid period (2 months), not 4.
        let r = compute_deadline(
            "unknown_type",
            NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
        );
        assert!(!r.recognized, "unknown type must have recognized=false");
        assert!(r.warning.is_some(), "unknown type must have a warning");
        // Fallback is 2 months (shortest), not 4 months (longest)
        assert_eq!(r.spec, DeadlineSpec::Months(2));
        assert_eq!(r.deadline, "2026-03-15");
    }

    #[test]
    fn test_all_seven_types_have_correct_spec() {
        assert_eq!(deadline_spec("first_exam"), DeadlineSpec::Months(4));
        assert_eq!(deadline_spec("second_rejection"), DeadlineSpec::Months(2));
        assert_eq!(deadline_spec("reject_review"), DeadlineSpec::Months(3));
        assert_eq!(
            deadline_spec("reexamination_request"),
            DeadlineSpec::Months(3)
        );
        assert_eq!(
            deadline_spec("reexamination_decision"),
            DeadlineSpec::Months(3)
        );
        assert_eq!(deadline_spec("admin_lawsuit"), DeadlineSpec::Months(3));
        assert_eq!(deadline_spec("abnormal"), DeadlineSpec::WorkDays(15));
    }

    #[test]
    fn test_known_types_are_recognized() {
        // #99: all valid types must have recognized=true and no warning
        for &oa_type in VALID_OA_TYPES {
            let r = compute_deadline(oa_type, NaiveDate::from_ymd_opt(2026, 1, 15).unwrap());
            assert!(r.recognized, "type '{}' must be recognized", oa_type);
            assert!(
                r.warning.is_none(),
                "type '{}' must have no warning",
                oa_type
            );
        }
    }

    #[test]
    fn test_valid_oa_types_matches_spec_count() {
        // #99: single source of truth — VALID_OA_TYPES must cover exactly
        // the 7 types that deadline_spec handles.
        assert_eq!(VALID_OA_TYPES.len(), 7);
    }

    #[tokio::test]
    async fn test_extreme_boundary_dates_do_not_panic() {
        for candidate in ["262143-12-01", "262142-12-01"] {
            let api_res = compute_deadline_api(axum::extract::Query(ComputeDeadlineParams {
                oa_type: "first_exam".to_string(),
                date: candidate.to_string(),
            }))
            .await;
            assert!(
                api_res.0.get("deadline").is_some() || api_res.0.get("error").is_some(),
                "extreme date {candidate} must return valid JSON without panic: {:?}",
                api_res.0
            );
        }

        let max_first_exam = compute_deadline("first_exam", NaiveDate::MAX);
        assert_eq!(max_first_exam.dispatch_date, NaiveDate::MAX.to_string());

        let max_abnormal = compute_deadline("abnormal", NaiveDate::MAX);
        assert_eq!(max_abnormal.dispatch_date, NaiveDate::MAX.to_string());
    }
}
