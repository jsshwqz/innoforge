//! 实验实测数据（CSV/TSV）HTTP 路由与 SVG 曲线输出。
//! 上游调用者：`src/common.rs` (`build_router_with_token`)、`templates/idea.html`。
//! 专属禁区：全部 DB 读写必须走 `spawn_blocking`；禁止伪造或补齐缺失数据。

use super::AppState;
use crate::db::experiments::{make_experiment_anchor, parse_experiment_table, ExperimentRecord};
use crate::pipeline::steps::deliverables::{
    render_simulation_svg, SimulationPlotData, SimulationSeries,
};
use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Json, Response},
};
use serde_json::json;

const SERIES_COLORS: &[&str] = &[
    "#2563eb", "#dc2626", "#16a34a", "#9333ea", "#ea580c", "#0891b2",
];

/// 将实测实验记录转为统一 SVG 绘图结构（标题显式带 `[Exp:<id>]` 真实出处锚点）。
pub fn experiment_record_to_plot_data(rec: &ExperimentRecord) -> SimulationPlotData {
    let series: Vec<SimulationSeries> = rec
        .series_names
        .iter()
        .zip(rec.series_values.iter())
        .enumerate()
        .map(|(i, (name, values))| SimulationSeries {
            label: name.clone(),
            color: SERIES_COLORS[i % SERIES_COLORS.len()].to_string(),
            dashed: false,
            values: values.clone(),
        })
        .collect();
    let note = rec
        .summary_stats
        .iter()
        .take(4)
        .map(|s| {
            format!(
                "{}: min={:.2}, max={:.2}, mean={:.2}, Δ={:+.2}",
                s.column, s.min, s.max, s.mean, s.delta
            )
        })
        .collect::<Vec<_>>()
        .join(" | ");
    SimulationPlotData {
        title: format!("{} {}", rec.anchor, rec.title),
        x_label: rec.x_column.clone(),
        y_label: "Measured Value".to_string(),
        x_values: rec.x_values.clone(),
        series,
        summary_note: note,
        from_step13: false,
    }
}

/// POST /api/ideas/:id/experiments — 上传/粘贴 CSV/TSV 实测数据并返回 `[Exp:<id>]` 锚点与 SVG。
pub async fn api_idea_experiments_create(
    State(s): State<AppState>,
    Path(idea_id): Path<String>,
    Json(req): Json<serde_json::Value>,
) -> Response {
    let raw_data = req
        .get("raw_data")
        .or_else(|| req.get("csv"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let format = req
        .get("format")
        .and_then(|v| v.as_str())
        .unwrap_or("csv")
        .to_ascii_lowercase();
    let title = req
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("实测实验数据")
        .to_string();
    let notes = req
        .get("notes")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let x_col = req
        .get("x_column")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from);

    let parsed = match parse_experiment_table(&raw_data, &format, x_col.as_deref()) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "status": "error", "error": e.to_string() })),
            )
                .into_response();
        }
    };

    let id = uuid::Uuid::new_v4().to_string();
    let anchor = make_experiment_anchor(&id);
    let normalized_fmt = if format == "tsv" { "tsv" } else { "csv" };
    let rec = ExperimentRecord {
        id: id.clone(),
        idea_id: idea_id.clone(),
        anchor,
        title,
        format: normalized_fmt.to_string(),
        x_column: parsed.x_column,
        x_values: parsed.x_values,
        series_names: parsed.series_names,
        series_values: parsed.series_values,
        summary_stats: parsed.summary_stats,
        row_count: parsed.row_count,
        notes,
        raw_csv: raw_data,
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    let db = s.db.clone();
    let rec_for_db = rec.clone();
    let idea_id_check = idea_id.clone();
    let saved = tokio::task::spawn_blocking(move || {
        if db.get_idea(&idea_id_check)?.is_none() {
            return Ok::<_, anyhow::Error>(false);
        }
        db.insert_experiment_record(&rec_for_db)?;
        Ok(true)
    })
    .await;

    match saved {
        Ok(Ok(true)) => {
            let svg = render_simulation_svg(&experiment_record_to_plot_data(&rec));
            (
                StatusCode::CREATED,
                Json(json!({
                    "status": "ok",
                    "experiment": rec,
                    "svg": svg,
                })),
            )
                .into_response()
        }
        Ok(Ok(false)) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "status": "error", "error": "创意项目不存在" })),
        )
            .into_response(),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "error": e.to_string() })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "error": format!("task join error: {e}") })),
        )
            .into_response(),
    }
}

/// GET /api/ideas/:id/experiments — 列出某创意下已回填的真实实验记录。
pub async fn api_idea_experiments_list(
    State(s): State<AppState>,
    Path(idea_id): Path<String>,
) -> Response {
    let db = s.db.clone();
    let res = tokio::task::spawn_blocking(move || db.list_experiment_records(&idea_id)).await;
    match res {
        Ok(Ok(records)) => (
            StatusCode::OK,
            Json(json!({
                "status": "ok",
                "count": records.len(),
                "experiments": records,
            })),
        )
            .into_response(),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "error": e.to_string() })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "error": format!("task join error: {e}") })),
        )
            .into_response(),
    }
}

/// DELETE /api/ideas/:id/experiments/:exp_id — 删除指定实测实验记录。
pub async fn api_idea_experiments_delete(
    State(s): State<AppState>,
    Path((idea_id, exp_id)): Path<(String, String)>,
) -> Response {
    let db = s.db.clone();
    let res =
        tokio::task::spawn_blocking(move || db.delete_experiment_record(&idea_id, &exp_id)).await;
    match res {
        Ok(Ok(true)) => (StatusCode::OK, Json(json!({ "status": "ok" }))).into_response(),
        Ok(Ok(false)) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "status": "error", "error": "实验记录不存在" })),
        )
            .into_response(),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "error": e.to_string() })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "error": format!("task join error: {e}") })),
        )
            .into_response(),
    }
}

/// GET /api/ideas/:id/experiments/:exp_id/svg — 直接输出真实实测数据曲线 SVG。
pub async fn api_idea_experiments_svg(
    State(s): State<AppState>,
    Path((idea_id, exp_id)): Path<(String, String)>,
) -> Response {
    let db = s.db.clone();
    let res =
        tokio::task::spawn_blocking(move || db.get_experiment_record(&idea_id, &exp_id)).await;
    match res {
        Ok(Ok(Some(rec))) => {
            let svg = render_simulation_svg(&experiment_record_to_plot_data(&rec));
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
                svg,
            )
                .into_response()
        }
        Ok(Ok(None)) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "status": "error", "error": "实验记录不存在" })),
        )
            .into_response(),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "error": e.to_string() })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "error": format!("task join error: {e}") })),
        )
            .into_response(),
    }
}
