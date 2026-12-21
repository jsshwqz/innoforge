//! 实验实测数据（CSV/TSV）持久化、确定性统计摘要与 `[Exp:<id>]` 锚点模块。
//! 上游调用者：`src/routes/experiments.rs`、`src/routes/idea_reports.rs`、`src/pipeline/steps/deliverables.rs`。
//! 专属禁区：严禁编造或插值补齐缺失实验数据；仅解析有限实数，超限/空数据/纯文本必须显式报错。

use crate::db::Database;
use anyhow::{anyhow, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};

/// 单次实验 CSV/TSV 最大体积（512 KiB）
pub const MAX_EXPERIMENT_BYTES: usize = 512 * 1024;
/// 最大解析数据行数
pub const MAX_EXPERIMENT_ROWS: usize = 500;
/// 最大数值系列列数
pub const MAX_EXPERIMENT_SERIES: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentSeriesStats {
    pub column: String,
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub first: f64,
    pub last: f64,
    pub delta: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentRecord {
    pub id: String,
    pub idea_id: String,
    pub anchor: String,
    pub title: String,
    pub format: String,
    pub x_column: String,
    pub x_values: Vec<f64>,
    pub series_names: Vec<String>,
    pub series_values: Vec<Vec<f64>>,
    pub summary_stats: Vec<ExperimentSeriesStats>,
    pub row_count: usize,
    pub notes: String,
    pub raw_csv: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct ParsedExperimentTable {
    pub x_column: String,
    pub x_values: Vec<f64>,
    pub series_names: Vec<String>,
    pub series_values: Vec<Vec<f64>>,
    pub summary_stats: Vec<ExperimentSeriesStats>,
    pub row_count: usize,
}

/// 解析 CSV 或 TSV 表格为确定性实测数据序列（拒绝非有限值与空表）。
pub fn parse_experiment_table(
    raw: &str,
    format: &str,
    x_column_hint: Option<&str>,
) -> Result<ParsedExperimentTable> {
    let trimmed = raw.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return Err(anyhow!(
            "实验数据为空，请粘贴或上传包含表头和数值行的 CSV/TSV"
        ));
    }
    if trimmed.len() > MAX_EXPERIMENT_BYTES {
        return Err(anyhow!(
            "实验数据体积超过上限（{} KiB）",
            MAX_EXPERIMENT_BYTES / 1024
        ));
    }

    let delim = match format.trim().to_ascii_lowercase().as_str() {
        "tsv" => '\t',
        "csv" => ',',
        _ => {
            let first_line = trimmed.lines().next().unwrap_or("");
            if first_line.matches('\t').count() > first_line.matches(',').count() {
                '\t'
            } else {
                ','
            }
        }
    };

    let mut non_empty_lines = trimmed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let header_line = non_empty_lines
        .next()
        .ok_or_else(|| anyhow!("缺少表头行"))?;
    let headers = split_delimited_line(header_line, delim);
    if headers.len() < 2 {
        return Err(anyhow!("至少需要 2 列数据（如 x 列与至少 1 条实测指标列）"));
    }

    let mut rows: Vec<Vec<String>> = Vec::new();
    for line in non_empty_lines {
        if rows.len() >= MAX_EXPERIMENT_ROWS {
            return Err(anyhow!(
                "数据行数超过单次上限（{} 行），请先按工况抽样或分组上传",
                MAX_EXPERIMENT_ROWS
            ));
        }
        let cols = split_delimited_line(line, delim);
        if cols.len() != headers.len() {
            return Err(anyhow!(
                "第 {} 行列数与表头不一致（表头 {} 列，实际 {} 列）",
                rows.len() + 2,
                headers.len(),
                cols.len()
            ));
        }
        rows.push(cols);
    }
    if rows.len() < 2 {
        return Err(anyhow!("至少需要 2 行实测数值记录才能生成有效趋势与统计"));
    }

    let x_idx = x_column_hint
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|hint| headers.iter().position(|h| h.eq_ignore_ascii_case(hint)))
        .unwrap_or(0);

    let mut x_values = Vec::with_capacity(rows.len());
    for (row_i, row) in rows.iter().enumerate() {
        let cell = row[x_idx].trim();
        let val = cell.parse::<f64>().ok().filter(|v| v.is_finite());
        match val {
            Some(v) => x_values.push(v),
            None => {
                // 若第 0 列为文本工况标签且用户未强制指定 X 列，回退为 1..=N 采样序号
                if x_idx == 0 && row_i == 0 {
                    x_values = (1..=rows.len()).map(|i| i as f64).collect();
                    break;
                }
                return Err(anyhow!(
                    "X 列「{}」第 {} 行不是有效数值：{}",
                    headers[x_idx],
                    row_i + 2,
                    cell
                ));
            }
        }
    }

    let mut series_names = Vec::new();
    let mut series_values = Vec::new();
    let mut summary_stats = Vec::new();

    for (col_idx, name) in headers.iter().enumerate() {
        if col_idx == x_idx {
            continue;
        }
        let mut vals = Vec::with_capacity(rows.len());
        let mut all_numeric = true;
        for row in &rows {
            let cell = row[col_idx].trim();
            match cell.parse::<f64>() {
                Ok(v) if v.is_finite() => vals.push(v),
                _ => {
                    all_numeric = false;
                    break;
                }
            }
        }
        if !all_numeric || vals.is_empty() {
            continue;
        }
        if series_names.len() >= MAX_EXPERIMENT_SERIES {
            break;
        }
        let stats = compute_stats(name, &vals);
        series_names.push(name.clone());
        series_values.push(vals);
        summary_stats.push(stats);
    }

    if series_names.is_empty() {
        return Err(anyhow!("未找到任何完整的数值实测列，请检查数据格式"));
    }

    Ok(ParsedExperimentTable {
        x_column: headers[x_idx].clone(),
        x_values,
        series_names,
        series_values,
        summary_stats,
        row_count: rows.len(),
    })
}

fn split_delimited_line(line: &str, delim: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            if in_quotes && chars.peek() == Some(&'"') {
                cur.push('"');
                let _ = chars.next();
            } else {
                in_quotes = !in_quotes;
            }
        } else if ch == delim && !in_quotes {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn compute_stats(column: &str, vals: &[f64]) -> ExperimentSeriesStats {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut sum = 0.0_f64;
    for &v in vals {
        min = min.min(v);
        max = max.max(v);
        sum += v;
    }
    let first = vals.first().copied().unwrap_or(0.0);
    let last = vals.last().copied().unwrap_or(0.0);
    let count = vals.len();
    let mean = if count == 0 {
        0.0
    } else {
        sum / (count as f64)
    };
    let round4 = |x: f64| (x * 10000.0).round() / 10000.0;
    ExperimentSeriesStats {
        column: column.to_string(),
        count,
        min: round4(min),
        max: round4(max),
        mean: round4(mean),
        first: round4(first),
        last: round4(last),
        delta: round4(last - first),
    }
}

pub fn make_experiment_anchor(id: &str) -> String {
    let short: String = id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(8)
        .collect();
    format!("[Exp:{short}]")
}

impl Database {
    pub fn insert_experiment_record(&self, rec: &ExperimentRecord) -> Result<()> {
        let conn = self.conn();
        conn.execute(
            "INSERT INTO experiment_records \
             (id, idea_id, anchor, title, format, x_column, x_values_json, series_names_json, \
              series_values_json, summary_json, row_count, notes, raw_csv, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                rec.id,
                rec.idea_id,
                rec.anchor,
                rec.title,
                rec.format,
                rec.x_column,
                serde_json::to_string(&rec.x_values)?,
                serde_json::to_string(&rec.series_names)?,
                serde_json::to_string(&rec.series_values)?,
                serde_json::to_string(&rec.summary_stats)?,
                rec.row_count as i64,
                rec.notes,
                rec.raw_csv,
                rec.created_at,
            ],
        )?;
        Ok(())
    }

    pub fn list_experiment_records(&self, idea_id: &str) -> Result<Vec<ExperimentRecord>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT id, idea_id, anchor, title, format, x_column, x_values_json, \
                    series_names_json, series_values_json, summary_json, row_count, \
                    notes, raw_csv, created_at \
             FROM experiment_records WHERE idea_id = ?1 ORDER BY created_at DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![idea_id], row_to_record)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_experiment_record(
        &self,
        idea_id: &str,
        exp_id: &str,
    ) -> Result<Option<ExperimentRecord>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT id, idea_id, anchor, title, format, x_column, x_values_json, \
                    series_names_json, series_values_json, summary_json, row_count, \
                    notes, raw_csv, created_at \
             FROM experiment_records WHERE idea_id = ?1 AND id = ?2",
        )?;
        let mut rows = stmt.query_map(params![idea_id, exp_id], row_to_record)?;
        match rows.next() {
            Some(r) => Ok(Some(r?)),
            None => Ok(None),
        }
    }

    pub fn delete_experiment_record(&self, idea_id: &str, exp_id: &str) -> Result<bool> {
        let conn = self.conn();
        let affected = conn.execute(
            "DELETE FROM experiment_records WHERE idea_id = ?1 AND id = ?2",
            params![idea_id, exp_id],
        )?;
        Ok(affected > 0)
    }
}

fn row_to_record(r: &rusqlite::Row<'_>) -> rusqlite::Result<ExperimentRecord> {
    let x_json: String = r.get(6)?;
    let names_json: String = r.get(7)?;
    let vals_json: String = r.get(8)?;
    let sum_json: String = r.get(9)?;
    let row_count_i64: i64 = r.get(10)?;
    Ok(ExperimentRecord {
        id: r.get(0)?,
        idea_id: r.get(1)?,
        anchor: r.get(2)?,
        title: r.get(3)?,
        format: r.get(4)?,
        x_column: r.get(5)?,
        x_values: serde_json::from_str(&x_json).unwrap_or_default(),
        series_names: serde_json::from_str(&names_json).unwrap_or_default(),
        series_values: serde_json::from_str(&vals_json).unwrap_or_default(),
        summary_stats: serde_json::from_str(&sum_json).unwrap_or_default(),
        row_count: row_count_i64.max(0) as usize,
        notes: r.get(11)?,
        raw_csv: r.get(12)?,
        created_at: r.get(13)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_csv_computes_deterministic_stats_and_rejects_bad_data() {
        let csv = "temp_c,efficiency_pct,loss_w\n25,80.5,12.0\n50,84.0,10.5\n75,88.5,8.0\n";
        let parsed = parse_experiment_table(csv, "csv", Some("temp_c")).expect("valid csv");
        assert_eq!(parsed.x_column, "temp_c");
        assert_eq!(parsed.row_count, 3);
        assert_eq!(parsed.series_names, vec!["efficiency_pct", "loss_w"]);
        assert!((parsed.summary_stats[0].delta - 8.0).abs() < 1e-6);
        assert!((parsed.summary_stats[1].min - 8.0).abs() < 1e-6);

        assert!(parse_experiment_table("", "csv", None).is_err());
        assert!(parse_experiment_table("a,b\n1,NaN\n2,3\n", "csv", None).is_err());
        assert!(parse_experiment_table("a,b\n1,2\n", "csv", None).is_err());
        assert!(parse_experiment_table("a,b\n1,foo\n2,bar\n", "csv", None).is_err());
    }

    #[test]
    fn db_crud_roundtrip_and_idea_isolation() {
        let db = Database::init(":memory:").expect("init db");
        let parsed = parse_experiment_table("t\ty\n0\t1.0\n1\t2.5\n2\t4.0\n", "tsv", None)
            .expect("valid tsv");
        let rec = ExperimentRecord {
            id: "exp123456789".to_string(),
            idea_id: "idea-a".to_string(),
            anchor: make_experiment_anchor("exp123456789"),
            title: "台架温升测试".to_string(),
            format: "tsv".to_string(),
            x_column: parsed.x_column,
            x_values: parsed.x_values,
            series_names: parsed.series_names,
            series_values: parsed.series_values,
            summary_stats: parsed.summary_stats,
            row_count: parsed.row_count,
            notes: "合成测试数据".to_string(),
            raw_csv: "t\ty\n0\t1.0\n1\t2.5\n2\t4.0".to_string(),
            created_at: "2026-12-21T00:00:00Z".to_string(),
        };
        db.insert_experiment_record(&rec).expect("insert");
        assert_eq!(rec.anchor, "[Exp:exp12345]");
        assert_eq!(db.list_experiment_records("idea-a").expect("list").len(), 1);
        assert!(db
            .list_experiment_records("idea-b")
            .expect("list b")
            .is_empty());
        assert!(!db
            .delete_experiment_record("idea-b", &rec.id)
            .expect("wrong idea"));
        assert!(db
            .delete_experiment_record("idea-a", &rec.id)
            .expect("delete"));
        assert!(db
            .get_experiment_record("idea-a", &rec.id)
            .expect("get")
            .is_none());
    }
}
