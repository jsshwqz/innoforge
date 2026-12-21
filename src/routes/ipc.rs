use axum::{extract::Path, extract::State, Json};
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
};
use std::time::{Duration, Instant};

use super::AppState;

const IPC_TREE_CACHE_JSON_KEY: &str = "ipc_tree_cache_json";
const IPC_TREE_CACHE_META_KEY: &str = "ipc_tree_cache_meta";
const IPC_TREE_LARGE_DB_ROWID: i64 = 20_000;
const IPC_TREE_MIN_REFRESH_SECS: u64 = 120;

struct IpcTreeCacheEntry {
    db_ptr: usize,
    db_path: Option<String>,
    patent_count: usize,
    max_rowid: i64,
    built_at: Instant,
    payload: Value,
}

static IPC_TREE_CACHE: OnceLock<Mutex<Option<IpcTreeCacheEntry>>> = OnceLock::new();
static IPC_TREE_REBUILDING: AtomicBool = AtomicBool::new(false);

struct IpcRebuildResetGuard;

impl Drop for IpcRebuildResetGuard {
    fn drop(&mut self) {
        IPC_TREE_REBUILDING.store(false, Ordering::SeqCst);
    }
}

fn ipc_tree_cache() -> &'static Mutex<Option<IpcTreeCacheEntry>> {
    IPC_TREE_CACHE.get_or_init(|| Mutex::new(None))
}

fn parse_saved_ipc_meta(raw: &str) -> Option<(usize, i64)> {
    let (cnt_s, rowid_s) = raw.trim().split_once(':')?;
    let cnt = cnt_s.trim().parse::<usize>().ok()?;
    let rowid = rowid_s.trim().parse::<i64>().ok()?;
    Some((cnt, rowid))
}

fn store_ipc_tree_ram_cache(
    db_ptr: usize,
    db_path: Option<String>,
    patent_count: usize,
    max_rowid: i64,
    payload: &Value,
) {
    let mut guard = ipc_tree_cache().lock().unwrap_or_else(|e| e.into_inner());
    *guard = Some(IpcTreeCacheEntry {
        db_ptr,
        db_path,
        patent_count,
        max_rowid,
        built_at: Instant::now(),
        payload: payload.clone(),
    });
}

fn ipc_tree_warming_payload() -> Value {
    json!({
        "status": "ok",
        "warming": true,
        "sections": [],
        "total_codes": 0,
        "message": "正在后台统计大库 IPC 分类树并写入缓存，请稍后刷新"
    })
}

fn rebuild_and_persist_ipc_tree(
    db: &Arc<crate::db::Database>,
    db_ptr: usize,
    db_path: Option<String>,
    persist_snapshot: bool,
    skip_exact_count: bool,
) -> anyhow::Result<Value> {
    let max_rowid = db.get_patent_max_rowid()?;
    let counts = db.get_ipc_code_counts()?;
    let payload = build_ipc_tree_payload(&counts);
    let patent_count = if skip_exact_count {
        payload["total_codes"].as_u64().unwrap_or(0) as usize
    } else {
        db.get_patent_table_watermark()?.0
    };
    store_ipc_tree_ram_cache(db_ptr, db_path, patent_count, max_rowid, &payload);
    if persist_snapshot {
        if let Ok(json_str) = serde_json::to_string(&payload) {
            let meta = format!("{patent_count}:{max_rowid}");
            let _ = db.set_setting(IPC_TREE_CACHE_JSON_KEY, &json_str);
            let _ = db.set_setting(IPC_TREE_CACHE_META_KEY, &meta);
        }
    }
    Ok(payload)
}

fn try_hydrate_ipc_tree_from_settings(
    db: &Arc<crate::db::Database>,
    db_ptr: usize,
    db_path: Option<String>,
) -> Option<(Value, i64)> {
    let settings = db
        .get_settings_subset(&[IPC_TREE_CACHE_JSON_KEY, IPC_TREE_CACHE_META_KEY])
        .ok()?;
    let json_raw = settings.get(IPC_TREE_CACHE_JSON_KEY)?;
    let payload: Value = serde_json::from_str(json_raw).ok()?;
    if payload.get("status").and_then(|v| v.as_str()) != Some("ok") {
        return None;
    }
    let (saved_count, saved_max_rowid) = settings
        .get(IPC_TREE_CACHE_META_KEY)
        .map(String::as_str)
        .and_then(parse_saved_ipc_meta)
        .unwrap_or((0, 0));
    store_ipc_tree_ram_cache(db_ptr, db_path, saved_count, saved_max_rowid, &payload);
    Some((payload, saved_max_rowid))
}

fn spawn_ipc_tree_background_refresh(
    db: Arc<crate::db::Database>,
    db_ptr: usize,
    db_path: Option<String>,
) {
    if IPC_TREE_REBUILDING
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    std::thread::spawn(move || {
        let _guard = IpcRebuildResetGuard;
        let _ = rebuild_and_persist_ipc_tree(&db, db_ptr, db_path, true, true);
    });
}

fn load_or_build_ipc_tree(db: &Arc<crate::db::Database>) -> anyhow::Result<Value> {
    let db_ptr = Arc::as_ptr(db) as usize;
    let db_path = db
        .main_db_file_path()
        .map(|p| p.to_string_lossy().to_string());
    let max_rowid = db.get_patent_max_rowid()?;

    // 小库保持逐次精确失效校验（兼顾单元测试确定性）；大库（>= 2 万行）走持久化快照 + stale-while-revalidate + 单飞预热
    if max_rowid < IPC_TREE_LARGE_DB_ROWID {
        let (patent_count, exact_rowid) = db.get_patent_table_watermark()?;
        {
            let guard = ipc_tree_cache().lock().unwrap_or_else(|e| e.into_inner());
            if let Some(entry) = guard.as_ref() {
                if entry.db_ptr == db_ptr
                    && entry.db_path == db_path
                    && entry.patent_count == patent_count
                    && entry.max_rowid == exact_rowid
                {
                    return Ok(entry.payload.clone());
                }
            }
        }
        return rebuild_and_persist_ipc_tree(db, db_ptr, db_path, false, false);
    }

    {
        let guard = ipc_tree_cache().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = guard.as_ref() {
            if entry.db_ptr == db_ptr && entry.db_path == db_path {
                if entry.max_rowid != max_rowid
                    && entry.built_at.elapsed() >= Duration::from_secs(IPC_TREE_MIN_REFRESH_SECS)
                {
                    spawn_ipc_tree_background_refresh(db.clone(), db_ptr, db_path.clone());
                }
                return Ok(entry.payload.clone());
            }
        }
    }

    if let Some((payload, saved_max_rowid)) =
        try_hydrate_ipc_tree_from_settings(db, db_ptr, db_path.clone())
    {
        if saved_max_rowid != max_rowid {
            spawn_ipc_tree_background_refresh(db.clone(), db_ptr, db_path);
        }
        return Ok(payload);
    }

    // 冷启动且无任何持久化快照时，严禁在 HTTP 请求内阻塞扫描 2.8GB 全表；改为单飞后台建树并秒回 warming 响应。
    spawn_ipc_tree_background_refresh(db.clone(), db_ptr, db_path);
    Ok(ipc_tree_warming_payload())
}

/// IPC Section names (top level A-H)
fn ipc_section_name(code: &str) -> &'static str {
    match code {
        "A" => "Human Necessities / 人类生活必需",
        "B" => "Operations & Transport / 作业与运输",
        "C" => "Chemistry & Metallurgy / 化学与冶金",
        "D" => "Textiles & Paper / 纺织与造纸",
        "E" => "Fixed Constructions / 固定建筑物",
        "F" => "Mechanical Engineering / 机械工程",
        "G" => "Physics / 物理",
        "H" => "Electricity / 电学",
        _ => "Unknown",
    }
}

/// 解析 `patents.ipc_codes` 字段（兼容 JSON 数组 `["F23D1/00","F23C7/00"]` 与逗号/分号分隔纯文本），
/// 返回归一化大写的有效 IPC 分类号列表（过滤掉 `[`、`"` 等语法噪音与非法部类）。
pub fn parse_ipc_code_list(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "[]" {
        return Vec::new();
    }
    let items: Vec<String> = if trimmed.starts_with('[') {
        serde_json::from_str::<Vec<String>>(trimmed).unwrap_or_else(|_| {
            trimmed
                .trim_matches(['[', ']'])
                .split([',', ';', '；', '|'])
                .map(str::to_string)
                .collect()
        })
    } else {
        trimmed
            .split([',', ';', '；', '|'])
            .map(str::to_string)
            .collect()
    };

    let mut out = Vec::new();
    for item in items {
        let cleaned = item
            .trim()
            .trim_matches(['"', '\'', '[', ']', ' '])
            .replace(' ', "")
            .to_uppercase();
        if let Some(first) = cleaned.chars().next() {
            if matches!(first, 'A'..='H') && !out.contains(&cleaned) {
                out.push(cleaned);
            }
        }
    }
    out
}

/// 将 `(ipc_codes_raw, row_count)` 聚合构建为 IPC 三级树 JSON（使用安全 Unicode 字符迭代，禁用裸字节切片）。
fn build_ipc_tree_payload(code_counts: &[(String, usize)]) -> Value {
    let mut section_counts: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();
    let mut class_counts: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();
    let mut subclass_counts: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();

    for (raw, weight) in code_counts {
        let w = *weight;
        if w == 0 {
            continue;
        }
        for code in parse_ipc_code_list(raw) {
            let chars: Vec<char> = code.chars().collect();
            let Some(&first) = chars.first() else {
                continue;
            };
            let section = first.to_string();
            *section_counts.entry(section).or_insert(0) += w;

            if chars.len() >= 3 {
                let class: String = chars.iter().take(3).collect();
                *class_counts.entry(class).or_insert(0) += w;
            }
            if chars.len() >= 4 {
                let subclass: String = chars.iter().take(4).collect();
                *subclass_counts.entry(subclass).or_insert(0) += w;
            }
        }
    }

    let mut section_keys: Vec<String> = section_counts.keys().cloned().collect();
    section_keys.sort();

    let sections: Vec<Value> = section_keys
        .iter()
        .map(|section_code| {
            let count = section_counts[section_code];
            let name = ipc_section_name(section_code);

            let mut class_keys: Vec<String> = class_counts
                .keys()
                .filter(|k| k.starts_with(section_code.as_str()))
                .cloned()
                .collect();
            class_keys.sort();

            let classes: Vec<Value> = class_keys
                .iter()
                .map(|class_code| {
                    let mut sub_keys: Vec<String> = subclass_counts
                        .keys()
                        .filter(|k| k.starts_with(class_code.as_str()))
                        .cloned()
                        .collect();
                    sub_keys.sort();

                    let subclasses: Vec<Value> = sub_keys
                        .iter()
                        .map(|sub_code| {
                            json!({
                                "code": sub_code,
                                "count": subclass_counts[sub_code],
                            })
                        })
                        .collect();

                    json!({
                        "code": class_code,
                        "count": class_counts[class_code],
                        "subclasses": subclasses,
                    })
                })
                .collect();

            json!({
                "code": section_code,
                "name": name,
                "count": count,
                "classes": classes,
            })
        })
        .collect();

    json!({
        "status": "ok",
        "sections": sections,
        "total_codes": section_counts.values().sum::<usize>(),
    })
}

/// GET /api/ipc/tree — build IPC tree from patents in database (with watermark cache)
pub async fn api_ipc_tree(State(s): State<AppState>) -> Json<Value> {
    let db = s.db.clone();
    match tokio::task::spawn_blocking(move || load_or_build_ipc_tree(&db)).await {
        Ok(Ok(payload)) => Json(payload),
        Ok(Err(e)) => Json(json!({"status":"error","message":e.to_string()})),
        Err(e) => Json(json!({"status":"error","message":format!("task join error: {e}")})),
    }
}

/// GET /api/ipc/:code/patents — get patents matching an IPC code prefix
pub async fn api_ipc_patents(State(s): State<AppState>, Path(code): Path<String>) -> Json<Value> {
    let code = code.trim().to_uppercase();
    let db = s.db.clone();
    let query_code = code.clone();
    match tokio::task::spawn_blocking(move || db.search_by_ipc(&query_code)).await {
        Ok(Ok(patents)) => Json(json!({
            "status": "ok",
            "code": code,
            "count": patents.len(),
            "patents": patents,
        })),
        Ok(Err(e)) => Json(json!({"status":"error","message":e.to_string()})),
        Err(e) => Json(json!({"status":"error","message":format!("task join error: {e}")})),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use crate::patent::Patent;

    #[test]
    fn parse_ipc_code_list_handles_json_arrays_and_delimited_strings() {
        assert_eq!(
            parse_ipc_code_list(r#"["F23D 1/00", "F23C7/00", "f23d1/00"]"#),
            vec!["F23D1/00", "F23C7/00"]
        );
        assert_eq!(
            parse_ipc_code_list("A61G10/02; H01M10/0525"),
            vec!["A61G10/02", "H01M10/0525"]
        );
        assert!(parse_ipc_code_list("[]").is_empty());
        assert!(parse_ipc_code_list("中文噪声").is_empty());
    }

    #[test]
    fn build_ipc_tree_classifies_json_arrays_into_valid_sections_not_brackets() {
        let payload = build_ipc_tree_payload(&[
            (r#"["F23D1/00","A61G10/02"]"#.to_string(), 3),
            ("F23C7/00".to_string(), 2),
        ]);
        let sections = payload["sections"].as_array().expect("sections array");
        let codes: Vec<&str> = sections.iter().filter_map(|s| s["code"].as_str()).collect();
        assert_eq!(codes, vec!["A", "F"]);
        assert_eq!(payload["total_codes"], 8);
        assert_eq!(sections[1]["count"], 5);
    }

    #[test]
    fn ipc_prefix_filter_section_f_does_not_false_match_g06f() {
        let db = Database::init(":memory:").expect("init db");
        let p_f = Patent {
            id: "ipc-f-1".into(),
            patent_number: "CN990301A".into(),
            title: "旋流燃烧器".into(),
            ipc_codes: r#"["F23D1/00"]"#.into(),
            ..Default::default()
        };
        let p_g = Patent {
            id: "ipc-g-1".into(),
            patent_number: "CN990302A".into(),
            title: "计算机数据处理".into(),
            ipc_codes: r#"["G06F16/00"]"#.into(),
            ..Default::default()
        };
        db.insert_patent(&p_f).expect("insert f");
        db.insert_patent(&p_g).expect("insert g");

        let hits = db.search_by_ipc("F").expect("search F");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0]["patent_number"], "CN990301A");
    }

    #[test]
    fn ipc_tree_cache_hits_and_invalidates_on_insert() {
        let db = Arc::new(Database::init(":memory:").expect("init db"));
        db.insert_patent(&Patent {
            id: "ipc-cache-1".into(),
            patent_number: "CN990401A".into(),
            title: "第一件热工专利".into(),
            ipc_codes: r#"["F23D1/00"]"#.into(),
            ..Default::default()
        })
        .expect("insert 1");

        let first = load_or_build_ipc_tree(&db).expect("first build");
        assert_eq!(first["total_codes"], 1);
        let second = load_or_build_ipc_tree(&db).expect("cached hit");
        assert_eq!(second["total_codes"], 1);

        // 插入新专利后，watermark (count, max_rowid) 改变，缓存必须立刻失效并重算
        db.insert_patent(&Patent {
            id: "ipc-cache-2".into(),
            patent_number: "CN990402A".into(),
            title: "第二件医用氧舱专利".into(),
            ipc_codes: r#"["A61G10/02"]"#.into(),
            ..Default::default()
        })
        .expect("insert 2");

        let third = load_or_build_ipc_tree(&db).expect("recomputed");
        assert_eq!(third["total_codes"], 2);
        let secs: Vec<&str> = third["sections"]
            .as_array()
            .expect("sections")
            .iter()
            .filter_map(|s| s["code"].as_str())
            .collect();
        assert_eq!(secs, vec!["A", "F"]);
    }

    #[test]
    fn ipc_tree_persists_snapshot_and_hydrates_on_cold_start() {
        let db = Arc::new(Database::init(":memory:").expect("init db"));
        db.insert_patent(&Patent {
            id: "ipc-persist-1".into(),
            patent_number: "CN990403A".into(),
            title: "半导体晶圆退火腔".into(),
            ipc_codes: r#"["H01L21/00"]"#.into(),
            ..Default::default()
        })
        .expect("insert");

        let db_ptr = Arc::as_ptr(&db) as usize;
        let built = rebuild_and_persist_ipc_tree(&db, db_ptr, None, true, true).expect("persist");
        assert_eq!(built["total_codes"], 1);

        let warming = ipc_tree_warming_payload();
        assert_eq!(warming["status"], "ok");
        assert_eq!(warming["warming"], true);
        assert_eq!(warming["total_codes"], 0);
        assert_eq!(warming["sections"].as_array().map(Vec::len), Some(0));

        // 清空内存缓存，模拟重启冷启动从 settings 秒级水合
        {
            let mut guard = ipc_tree_cache().lock().unwrap_or_else(|e| e.into_inner());
            *guard = None;
        }
        let (hydrated, saved_rowid) =
            try_hydrate_ipc_tree_from_settings(&db, db_ptr, None).expect("hydrate from settings");
        assert_eq!(saved_rowid, 1);
        assert_eq!(hydrated["total_codes"], 1);
    }
}
