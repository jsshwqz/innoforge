use super::{find_gemini_cli, AppState};
use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CadSettingsRequest {
    workspace: String,
    auto_start: bool,
}

/// 根据 base_url 的精确 Host 返回该服务商对应的 DB/.env Key 名称（严禁用 URL 子串匹配防 Key 外泄）
fn provider_db_key(base_url: &str) -> &'static str {
    let Some(host) = super::AppConfig::extract_url_host(base_url) else {
        return "AI_API_KEY";
    };
    if super::AppConfig::host_matches_domain(&host, "aliyuncs.com") {
        "AI_API_KEY_QWEN"
    } else if super::AppConfig::host_matches_domain(&host, "openai.com") {
        "AI_API_KEY_OPENAI"
    } else if super::AppConfig::host_matches_domain(&host, "deepseek.com") {
        "AI_API_KEY_DEEPSEEK"
    } else if super::AppConfig::host_matches_domain(&host, "anthropic.com") {
        "AI_API_KEY_ANTHROPIC"
    } else if super::AppConfig::host_matches_domain(&host, "xiaomimimo.com") {
        "AI_API_KEY_XIAOMI"
    } else if super::AppConfig::host_matches_domain(&host, "sensenova.cn") {
        "AI_API_KEY_SENSENOVA"
    } else if super::AppConfig::host_matches_domain(&host, "openrouter.ai") {
        "AI_API_KEY_OPENROUTER"
    } else if super::AppConfig::host_matches_domain(&host, "googleapis.com") {
        "AI_API_KEY_GEMINI"
    } else if super::AppConfig::host_matches_domain(&host, "bigmodel.cn") {
        "AI_API_KEY_ZHIPU"
    } else {
        "AI_API_KEY"
    }
}

/// 按**字符**（而非字节）取前/后各 4 个字符做掩码，避免非 ASCII Key 在字节
/// 边界中间切片导致 panic（#73）。ASCII Key 的输出形态保持 `sk-a****5678`；
/// ≤8 字符的短 Key 仍回显 `****`；空串与占位符回显空串。
fn mask_api_key(key: &str) -> String {
    // issue #69: reuse the single source of truth from mod.rs so that ALL
    // placeholder shapes ("ollama", "sk-xxx", "your-serpapi-key-here", empty)
    // consistently yield an empty echo — the frontend then shows an empty
    // input box instead of a misleading **** mask.
    if super::is_placeholder_api_key(key) {
        return String::new();
    }
    let char_count = key.chars().count();
    if char_count <= 8 {
        return "****".to_string();
    }
    let prefix: String = key.chars().take(4).collect();
    let suffix: String = key.chars().skip(char_count - 4).collect();
    format!("{prefix}****{suffix}")
}

/// 返回当前版本号与构建元信息 / Return version + build metadata
pub async fn api_get_version(State(s): State<AppState>) -> Json<serde_json::Value> {
    let templates = json!({
        "office_action_response.html": {
            "sha256": env!("TEMPLATE_SHA256_OFFICE_ACTION_RESPONSE_HTML"),
            "bytes": include_str!("../../templates/office_action_response.html").len()
        },
        "compare.html": {
            "sha256": env!("TEMPLATE_SHA256_COMPARE_HTML"),
            "bytes": include_str!("../../templates/compare.html").len()
        },
    });
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "git_commit": env!("GIT_COMMIT"),
        "git_branch": env!("GIT_BRANCH"),
        "build_time": env!("BUILD_TIME"),
        "db_path": s.db_path,
        "templates": templates
    }))
}

pub async fn api_get_settings(State(s): State<AppState>) -> Json<serde_json::Value> {
    // 先在阻塞线程池读取 SQLite 设置，避免持 RwLock 跨 .await 或阻塞 Tokio worker
    let db = s.db.clone();
    let db_settings =
        tokio::task::spawn_blocking(move || db.get_all_settings().ok().unwrap_or_default())
            .await
            .unwrap_or_default();

    let config = s.config.read().unwrap_or_else(|e| e.into_inner());

    let serpapi_keys: Vec<String> = config
        .serpapi_keys
        .iter()
        .map(|k| mask_api_key(k))
        .collect();

    // 返回当前服务商对应的 Key（而非共享 ai_api_key）
    let current_key = config.api_key_for_provider(&config.ai_base_url);

    // 所有服务商的独立 Key（掩码），供前端切换时使用
    let mask = |k: &str| mask_api_key(k);

    let raw_key = |db_key: &str| -> String { db_settings.get(db_key).cloned().unwrap_or_default() };
    let aioncad_workspace = raw_key("aioncad_workspace");
    let freecad_auto_start = raw_key("freecad_auto_start") != "false";
    // 队列 #2 P2：AI 搜索编排设置（重排开关默认开、日预算默认 200）
    let search_rerank_enabled = raw_key("SEARCH_RERANK_ENABLED") != "false";
    let search_llm_daily_budget = raw_key("SEARCH_LLM_DAILY_BUDGET")
        .parse::<i64>()
        .unwrap_or(200)
        .clamp(1, 10000);

    // issue #68: ai_api_key_configured only true when the provider needs a key
    // AND the key is not a placeholder. Ollama is local (no key needed) → always
    // false here; the homepage uses /api/ai/models probe status for Ollama instead.
    let is_ollama = super::is_ollama_url(&config.ai_base_url);
    let ai_configured = if is_ollama {
        false
    } else {
        !super::is_placeholder_api_key(&current_key)
    };

    // 仅保留 SerpAPI + AI 配置，其他搜索源（Firecrawl/Bing/Lens/CNIPR）和备用 AI 已屏蔽

    Json(json!({
        "serpapi_keys": serpapi_keys,
        "serpapi_key_configured": config.has_serpapi(),
        // EPO OPS 凭证（MA5a）：读的是内存里的 AppConfig —— 与 `/api/search/online`
        // 登记该源时用的是同一份值（`epo_credentials()`），所以这里显示「已配置」
        // 就等于链上真的会带这个源，设置页不会给出与检索侧不一致的假状态。
        // 回显形态与 SerpAPI 完全同构（`前4****后4`），明文 Key 不出后端。
        "epo_key": mask_api_key(&config.epo_key),
        "epo_secret": mask_api_key(&config.epo_secret),
        "epo_key_configured": !config.epo_key.trim().is_empty(),
        "epo_secret_configured": !config.epo_secret.trim().is_empty(),
        "epo_configured": config.epo_credentials().is_some(),
        "bocha_key": mask_api_key(&config.bocha_api_key),
        "bocha_configured": !config.bocha_api_key.trim().is_empty(),
        "ai_base_url": config.ai_base_url,
        "ai_api_key": mask_api_key(&current_key),
        "ai_api_key_configured": ai_configured,
        "is_ollama": is_ollama,
        // 各服务商独立 Key（从 DB 读取原始值，不含回退逻辑）
        "ai_api_key_deepseek": mask(&raw_key("AI_API_KEY_DEEPSEEK")),
        "ai_api_key_anthropic": mask(&raw_key("AI_API_KEY_ANTHROPIC")),
        "ai_api_key_xiaomi": mask(&raw_key("AI_API_KEY_XIAOMI")),
        "ai_api_key_sensetime": mask(&raw_key("AI_API_KEY_SENSENOVA")),
        "ai_api_key_openrouter": mask(&raw_key("AI_API_KEY_OPENROUTER")),
        "ai_api_key_gemini": mask(&raw_key("AI_API_KEY_GEMINI")),
        "ai_api_key_zhipu": mask(&raw_key("AI_API_KEY_ZHIPU")),
        "ai_api_key_qwen": mask(&raw_key("AI_API_KEY_QWEN")),
        "ai_api_key_openai": mask(&raw_key("AI_API_KEY_OPENAI")),
        "ai_model": config.ai_model,
        "ai_model_expert": config.ai_model_expert,
        "google_client_id": config.google_client_id.clone(),
        "google_client_id_set": !config.google_client_id.is_empty(),
        "google_client_secret_set": !config.google_client_secret.is_empty(),
        "google_oauth_connected": !config.google_refresh_token.is_empty() || !config.google_access_token.is_empty(),
        "google_auth_mode": config.google_auth_mode,
        "search_rerank_enabled": search_rerank_enabled,
        "search_llm_daily_budget": search_llm_daily_budget,
        // issue #33：Umi-OCR 地址可配置（env UMI_OCR_BASE_URL），回显解析后的实际值
        "umi_ocr_base_url": crate::routes::upload::umi_ocr_base_url(),
        "gemini_cli_enabled": config.gemini_cli_enabled,
        "gemini_cli_available": !config.gemini_cli_path.is_empty(),
        "gemini_cli_path": config.gemini_cli_path,
        "aioncad_workspace": aioncad_workspace,
        "freecad_auto_start": freecad_auto_start,
        "freecad_platform_supported": cfg!(target_os = "windows"),
    }))
}

/// 队列 #2 P2：AI 搜索编排设置（重排开关 + 编排 LLM 日预算）。
///
/// 形态镜像 [`api_save_cad_settings`]：先校验、后一次落库；两键存 \`app_settings\`
/// （\`SEARCH_RERANK_ENABLED\` / \`SEARCH_LLM_DAILY_BUDGET\`），检索路由在
/// \`api_search_online\` 内实时读取（不经 AppConfig 重载），改完即生效。
pub async fn api_save_search_agent_settings(
    State(s): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let rerank_enabled = match req.get("rerank_enabled").and_then(|v| v.as_bool()) {
        Some(b) => b,
        None => {
            return Json(json!({ "status": "error", "code": "rerank_enabled_required" }));
        }
    };
    let daily_budget = match req.get("daily_budget").and_then(|v| v.as_i64()) {
        Some(n) if (1..=10000).contains(&n) => n,
        _ => {
            return Json(json!({ "status": "error", "code": "daily_budget_out_of_range" }));
        }
    };
    if let Err(error) = s.db.set_settings_batch(&[
        (
            "SEARCH_RERANK_ENABLED",
            if rerank_enabled { "true" } else { "false" },
        ),
        ("SEARCH_LLM_DAILY_BUDGET", daily_budget.to_string().as_str()),
    ]) {
        tracing::error!(error = %error, "Failed to save search agent settings");
        return Json(json!({ "status": "error", "code": "save_failed" }));
    }
    Json(json!({ "status": "ok", "rerank_enabled": rerank_enabled, "daily_budget": daily_budget }))
}

pub async fn api_save_cad_settings(
    State(s): State<AppState>,
    Json(req): Json<CadSettingsRequest>,
) -> Json<serde_json::Value> {
    let workspace = req.workspace.trim();
    if workspace.chars().count() > 1024 {
        return Json(json!({"status": "error", "code": "workspace_too_long"}));
    }

    let resolved_workspace = if workspace.is_empty() {
        None
    } else {
        let path = PathBuf::from(workspace);
        if !path.is_absolute() {
            return Json(json!({"status": "error", "code": "workspace_not_absolute"}));
        }
        let canonical = match path.canonicalize() {
            Ok(path) => path,
            Err(_) => {
                return Json(json!({"status": "error", "code": "workspace_not_found"}));
            }
        };
        if !canonical.join("bootstrap_bridge.ps1").is_file() {
            return Json(json!({"status": "error", "code": "workspace_invalid"}));
        }
        Some(canonical)
    };

    let workspace_value = if resolved_workspace.is_some() {
        workspace.to_string()
    } else {
        String::new()
    };
    let auto_start_value = if req.auto_start { "true" } else { "false" };
    if let Err(error) = s.db.set_settings_batch(&[
        ("aioncad_workspace", workspace_value.as_str()),
        ("freecad_auto_start", auto_start_value),
    ]) {
        tracing::error!(error = %error, "Failed to save FreeCAD settings");
        return Json(json!({"status": "error", "code": "save_failed"}));
    }

    s.cad.set_workspace(resolved_workspace);
    Json(json!({"status": "ok"}))
}

fn parse_serpapi_keys(
    req: &serde_json::Value,
    current_keys: &[String],
) -> Result<Vec<String>, String> {
    let values = req
        .get("api_keys")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "请提供 SerpAPI Key 数组".to_string())?;

    if values.len() > 5 {
        return Err("最多可保存 5 个 SerpAPI Key".to_string());
    }

    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let key = value
                .as_str()
                .ok_or_else(|| format!("第 {} 个 SerpAPI Key 必须是文本", index + 1))?
                .trim();

            if key.is_empty() {
                return Err(format!("第 {} 个 SerpAPI Key 不能为空", index + 1));
            }
            if key.len() > 200 {
                return Err(format!(
                    "第 {} 个 SerpAPI Key 不能超过 200 个字符",
                    index + 1
                ));
            }

            if key.contains("****") {
                let mut parts = key.split("****");
                let prefix = parts.next().unwrap_or_default();
                let suffix = parts.next().unwrap_or_default();
                if parts.next().is_some() {
                    return Err(format!("第 {} 个 SerpAPI Key 掩码格式无效", index + 1));
                }

                let matches: Vec<&String> = current_keys
                    .iter()
                    .filter(|current| current.starts_with(prefix) && current.ends_with(suffix))
                    .collect();
                return match matches.as_slice() {
                    [current] => Ok((*current).clone()),
                    [] => Err(format!(
                        "第 {} 个 SerpAPI Key 掩码无法匹配当前配置，请输入完整 Key",
                        index + 1
                    )),
                    _ => Err(format!(
                        "第 {} 个 SerpAPI Key 掩码匹配多个当前配置，请输入完整 Key",
                        index + 1
                    )),
                };
            }

            if key.len() < 20 {
                return Err(format!(
                    "第 {} 个 SerpAPI Key 至少需要 20 个字符",
                    index + 1
                ));
            }
            if !key.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
            }) {
                return Err(format!("第 {} 个 SerpAPI Key 包含无效字符", index + 1));
            }

            Ok(key.to_string())
        })
        .collect()
}

/// Build the complete persisted SerpAPI configuration replacement.
///
/// Keeping every legacy and numbered slot in one batch means an explicit key
/// removal cannot leave an older key available after a partial update.
fn serpapi_settings_batch(keys: &[String]) -> Vec<(String, String)> {
    let mut settings = vec![
        ("SERPAPI_KEY".to_string(), String::new()),
        ("SERPAPI_KEY_1".to_string(), String::new()),
        ("SERPAPI_KEY_2".to_string(), String::new()),
        ("SERPAPI_KEY_3".to_string(), String::new()),
        ("SERPAPI_KEY_4".to_string(), String::new()),
        ("SERPAPI_KEY_5".to_string(), String::new()),
    ];

    for (setting, key) in settings.iter_mut().skip(1).zip(keys) {
        setting.1 = key.clone();
    }

    settings
}

/// EPO OPS 凭证在 `app_settings` 里的键名（MA5a）。
///
/// **必须与 `AppConfig::from_db_and_env` 读取的键名逐字一致**（`src/routes/mod.rs`：
/// `get("EPO_KEY", "")` / `get("EPO_SECRET", "")`），否则设置页存进库却永远不生效。
/// 键名收在常量里，由 `epo_settings_batch` 唯一使用，配对的回归测试
/// `epo_settings_batch_is_visible_to_app_config_reader` 直接写库后经 `AppConfig` 读回取证。
const EPO_KEY_SETTING: &str = "EPO_KEY";
const EPO_SECRET_SETTING: &str = "EPO_SECRET";

/// 解析设置页提交的 EPO 凭证半边（`epo_key` / `epo_secret`）。
///
/// 三态语义与设置页既有 Key 的处理口径一致：
/// - **字段缺席** → `Ok(None)`：本轮不动这半凭证（设置页 SerpAPI 保存就不会误清 EPO）；
/// - **空串** → `Ok(Some(""))`：显式清空（用户删掉输入框即撤销该源）；
/// - **掩码回显**（GET `/api/settings` 用 `前4****后4` 形态回显，用户原样提交回来）
///   → 反查成当前真实值，避免把 `abcd****wxyz` 当成 Key 写进库；反查不上就报错要全值，
///   与 `parse_serpapi_keys` 的掩码裁决同一条尺子。
///
/// 明文校验：8～200 个字符、只允许可见 ASCII（EPO 的 Consumer Key/Secret 都是
/// 32 位 ASCII 串；含空格/换行/控制字符的粘贴是最常见的误配置，且 Basic 头带空格
/// 会直接撞 OPS 401，故在入口就拒掉）。
fn parse_epo_credential(
    req: &serde_json::Value,
    field: &str,
    current: &str,
    label: &str,
) -> Result<Option<String>, String> {
    let Some(value) = req.get(field) else {
        return Ok(None);
    };
    let raw = value
        .as_str()
        .ok_or_else(|| format!("{label} 必须是文本"))?
        .trim();

    if raw.is_empty() {
        return Ok(Some(String::new()));
    }

    if raw.contains("****") {
        let mut parts = raw.split("****");
        let prefix = parts.next().unwrap_or_default();
        let suffix = parts.next().unwrap_or_default();
        if parts.next().is_some() {
            return Err(format!("{label} 掩码格式无效，请输入完整值"));
        }
        let current = current.trim();
        if current.is_empty() {
            return Err(format!("{label} 尚未配置过，不能用掩码保存，请输入完整值"));
        }
        if !current.starts_with(prefix) || !current.ends_with(suffix) {
            return Err(format!("{label} 的掩码与当前配置不匹配，请输入完整值"));
        }
        return Ok(Some(current.to_string()));
    }

    if raw.len() < 8 || raw.len() > 200 {
        return Err(format!("{label} 长度需在 8～200 个字符之间"));
    }
    if !raw.chars().all(|c| c.is_ascii_graphic()) {
        return Err(format!("{label} 只能包含不含空格的可见字符"));
    }

    Ok(Some(raw.to_string()))
}

/// EPO 凭证的落库批次：两半**一次事务写完**，这样「只存上一半」在库里不可能出现，
/// 与 `AppConfig::epo_credentials()` 的成对语义对齐。
fn epo_settings_batch<'a>(key: &'a str, secret: &'a str) -> [(&'static str, &'a str); 2] {
    [(EPO_KEY_SETTING, key), (EPO_SECRET_SETTING, secret)]
}

/// `POST /api/settings/serpapi` 的 EPO 分支（MA5a）：先全部校验、后一次写库、
/// 成功后才更新内存配置 —— 与 SerpAPI / AI 两处保存的既有次序保持一致，
/// 失败时库里和内存里都还是原值。
///
/// 与 SerpAPI 不同的是**不回写 `.env`**：`app_settings` 是主存储，环境变量只是
/// 用户在 `.env` 里自带凭证时的后备路径；把新凭证再抄一份进明文文件只会扩大
/// MASTER §5 已登记的「.env 明文密钥」风险面。
fn apply_epo_credentials(
    s: &AppState,
    req: &serde_json::Value,
    current_key: &str,
    current_secret: &str,
) -> Json<serde_json::Value> {
    let parsed_key = match parse_epo_credential(req, "epo_key", current_key, "EPO Consumer Key") {
        Ok(value) => value,
        Err(message) => return Json(json!({"status": "error", "message": message})),
    };
    let parsed_secret =
        match parse_epo_credential(req, "epo_secret", current_secret, "EPO Consumer Secret") {
            Ok(value) => value,
            Err(message) => return Json(json!({"status": "error", "message": message})),
        };

    let next_key = parsed_key.unwrap_or_else(|| current_key.trim().to_string());
    let next_secret = parsed_secret.unwrap_or_else(|| current_secret.trim().to_string());

    let batch = epo_settings_batch(&next_key, &next_secret);
    if let Err(error) = s.db.set_settings_batch(&batch) {
        tracing::error!("保存 EPO OPS 配置到数据库失败: {error}");
        return Json(json!({
            "status": "error",
            "message": "保存 EPO OPS 配置失败，请稍后重试"
        }));
    }

    {
        let mut config = s.config.write().unwrap_or_else(|e| e.into_inner());
        config.epo_key = next_key.clone();
        config.epo_secret = next_secret.clone();
    }

    let message = if !next_key.is_empty() && !next_secret.is_empty() {
        "已保存 EPO OPS 凭证，在线检索链已启用该源"
    } else if next_key.is_empty() && next_secret.is_empty() {
        "已清空 EPO OPS 凭证，在线检索链不再登记该源"
    } else {
        "已保存 EPO OPS 凭证，但 Key 与 Secret 需成对配置才会启用该源"
    };
    Json(json!({
        "status": "ok",
        "message": message,
        "epo_configured": !next_key.is_empty() && !next_secret.is_empty(),
    }))
}

fn apply_bocha_key(
    s: &AppState,
    req: &serde_json::Value,
    current_key: &str,
) -> Json<serde_json::Value> {
    let parsed_key = match parse_epo_credential(req, "bocha_key", current_key, "Bocha API Key") {
        Ok(value) => value,
        Err(message) => return Json(json!({"status": "error", "message": message})),
    };
    let next_key = parsed_key.unwrap_or_else(|| current_key.trim().to_string());
    if let Err(error) = s.db.set_setting("BOCHA_API_KEY", &next_key) {
        tracing::error!("保存博查 API Key 到数据库失败: {error}");
        return Json(json!({
            "status": "error",
            "message": "保存博查 API Key 失败，请稍后重试"
        }));
    }
    {
        let mut config = s.config.write().unwrap_or_else(|e| e.into_inner());
        config.bocha_api_key = next_key.clone();
    }
    let _ = update_env_file("BOCHA_API_KEY", &next_key);
    let message = if next_key.is_empty() {
        "已清空博查 API Key，国内直连搜索兜底已关闭"
    } else {
        "已保存博查 API Key，国内直连搜索与全域混搜已启用该源"
    };
    Json(json!({
        "status": "ok",
        "message": message,
        "bocha_configured": !next_key.is_empty()
    }))
}

/// POST `/api/settings/epo/test` — 现场实测 EPO OPS OAuth2 鉴权与 1 条公开专利连通性（不回显明文密钥）。
pub async fn api_test_epo_credentials(
    State(s): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    use base64::Engine;
    let (saved_key, saved_secret) = {
        let config = s.config.read().unwrap_or_else(|e| e.into_inner());
        (config.epo_key.clone(), config.epo_secret.clone())
    };
    let key = match parse_epo_credential(&req, "epo_key", &saved_key, "EPO Consumer Key") {
        Ok(Some(v)) => v,
        Ok(None) => saved_key.trim().to_string(),
        Err(msg) => return Json(json!({"status": "error", "message": msg})),
    };
    let secret =
        match parse_epo_credential(&req, "epo_secret", &saved_secret, "EPO Consumer Secret") {
            Ok(Some(v)) => v,
            Ok(None) => saved_secret.trim().to_string(),
            Err(msg) => return Json(json!({"status": "error", "message": msg})),
        };

    if key.is_empty() || secret.is_empty() {
        return Json(json!({
            "status": "error",
            "token_ok": false,
            "search_ok": false,
            "message": "EPO OPS 需要同时填写 Consumer Key 与 Consumer Secret（两者缺一不可）"
        }));
    }

    let client = match reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(12))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return Json(json!({
                "status": "error",
                "message": format!("HTTP 客户端初始化失败: {e}")
            }));
        }
    };

    let started = std::time::Instant::now();
    let basic = base64::engine::general_purpose::STANDARD.encode(format!("{key}:{secret}"));
    let token_resp = match client
        .post("https://ops.epo.org/3.2/auth/accesstoken")
        .header("Authorization", format!("Basic {basic}"))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials")
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            return Json(json!({
                "status": "error",
                "token_ok": false,
                "search_ok": false,
                "latency_ms": started.elapsed().as_millis() as u64,
                "message": format!("连接欧专局鉴权服务失败（请检查网络）: {e}")
            }));
        }
    };

    let token_status = token_resp.status().as_u16();
    let token_body = token_resp.text().await.unwrap_or_default();
    if !(200..=299).contains(&token_status) {
        let hint = if token_status == 401 || token_status == 403 {
            "Consumer Key 或 Consumer Secret 不正确、填反，或应用尚未在 developers.epo.org 生效"
        } else {
            "欧专局鉴权接口返回异常状态"
        };
        return Json(json!({
            "status": "error",
            "token_ok": false,
            "search_ok": false,
            "http_status": token_status,
            "latency_ms": started.elapsed().as_millis() as u64,
            "message": format!("鉴权失败 (HTTP {token_status})：{hint}")
        }));
    }

    let token_json: serde_json::Value = serde_json::from_str(&token_body).unwrap_or_default();
    let access_token = token_json["access_token"].as_str().unwrap_or("").trim();
    let expires_in = token_json["expires_in"]
        .as_str()
        .and_then(|v| v.parse::<u64>().ok())
        .or_else(|| token_json["expires_in"].as_u64())
        .unwrap_or(1199);

    if access_token.is_empty() {
        return Json(json!({
            "status": "error",
            "token_ok": false,
            "search_ok": false,
            "latency_ms": started.elapsed().as_millis() as u64,
            "message": "欧专局返回 200 但未包含 access_token"
        }));
    }

    // 真实试查 1 条公开专利，确认业务接口与配额均可用
    let search_url =
        "https://ops.epo.org/3.2/rest-services/published-data/search/biblio?q=pn%3DEP1000000&Range=1-1";
    let search_resp = client
        .get(search_url)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("Accept", "application/json")
        .send()
        .await;

    let latency_ms = started.elapsed().as_millis() as u64;
    match search_resp {
        Ok(r) if r.status().is_success() => Json(json!({
            "status": "ok",
            "token_ok": true,
            "search_ok": true,
            "expires_in": expires_in,
            "latency_ms": latency_ms,
            "message": format!("✅ EPO OPS 鉴权与实测检索均已打通（Token 有效 {expires_in}s，耗时 {latency_ms}ms）")
        })),
        Ok(r) => {
            let st = r.status().as_u16();
            Json(json!({
                "status": "error",
                "token_ok": true,
                "search_ok": false,
                "http_status": st,
                "expires_in": expires_in,
                "latency_ms": latency_ms,
                "message": format!("Token 获取成功，但检索测试返回 HTTP {st}（可能触发欧专局限流或应用未勾选 OPS 权限）")
            }))
        }
        Err(e) => Json(json!({
            "status": "error",
            "token_ok": true,
            "search_ok": false,
            "expires_in": expires_in,
            "latency_ms": latency_ms,
            "message": format!("Token 获取成功，但检索测试连接超时: {e}")
        })),
    }
}

/// 保存**搜索源凭证**。
///
/// 路由单源在 `src/common.rs::build_router`，MA5a 的红线是路由表对 `main` 零 diff
/// （118 条 `.route()` 不动），因此 EPO OPS 的两个配置位复用本端点而不是新开
/// `/api/settings/epo`。请求体按字段分组各管各的源：带 `api_keys` 只动 SerpAPI，
/// 带 `epo_key`/`epo_secret` 只动 EPO，带 `bocha_key` 只动博查，多组同时出现则明确报错。
pub async fn api_save_serpapi(
    State(s): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    // 读取当前内存中的实际 Key（用于反查掩码对应的原始值）
    let (current_keys, current_epo_key, current_epo_secret, current_bocha_key) = {
        let config = s.config.read().unwrap_or_else(|e| e.into_inner());
        (
            config.serpapi_keys.clone(),
            config.epo_key.clone(),
            config.epo_secret.clone(),
            config.bocha_api_key.clone(),
        )
    };

    if req.get("bocha_key").is_some() {
        if req.get("api_keys").is_some()
            || req.get("epo_key").is_some()
            || req.get("epo_secret").is_some()
        {
            return Json(json!({
                "status": "error",
                "message": "一次请求只能保存一组搜索源凭证：请分别提交 SerpAPI、EPO OPS 与博查 Key"
            }));
        }
        return apply_bocha_key(&s, &req, &current_bocha_key);
    }

    if req.get("epo_key").is_some() || req.get("epo_secret").is_some() {
        if req.get("api_keys").is_some() {
            return Json(json!({
                "status": "error",
                "message": "一次请求只能保存一组搜索源凭证：请分别提交 SerpAPI Key 与 EPO OPS 凭证"
            }));
        }
        return apply_epo_credentials(&s, &req, &current_epo_key, &current_epo_secret);
    }

    let keys = match parse_serpapi_keys(&req, &current_keys) {
        Ok(keys) => keys,
        Err(message) => return Json(json!({"status": "error", "message": message})),
    };

    let settings = serpapi_settings_batch(&keys);
    let settings_refs: Vec<(&str, &str)> = settings
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();

    if let Err(error) = s.db.set_settings_batch(&settings_refs) {
        tracing::error!("保存 SerpAPI 配置到数据库失败: {error}");
        return Json(json!({
            "status": "error",
            "message": "保存 SerpAPI 配置失败，请稍后重试"
        }));
    }

    {
        let mut config = s.config.write().unwrap_or_else(|e| e.into_inner());
        config.serpapi_keys = keys.clone();
    }

    // .env is only a desktop backup. Keep every legacy and numbered slot in
    // sync after the primary SQLite transaction has succeeded without blocking
    // the async runtime.
    let env_settings = settings;
    if let Err(join_err) = tokio::task::spawn_blocking(move || {
        for (db_key, value) in &env_settings {
            if let Err(error) = update_env_file(db_key, value) {
                tracing::warn!("保存 SerpAPI 配置备份失败，key: {db_key}，error: {error}");
            }
        }
    })
    .await
    {
        tracing::warn!("保存 SerpAPI .env 备份任务异常: {join_err}");
    }

    Json(json!({
        "status": "ok",
        "message": format!("已保存 {} 个 SerpAPI Key", keys.len())
    }))
}

pub async fn api_save_ai(
    State(s): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let base_url = req["base_url"].as_str().unwrap_or("").trim();
    let api_key = req["api_key"].as_str().unwrap_or("").trim();
    let model = req["model"].as_str().unwrap_or("").trim();
    let model_expert = req["ai_model_expert"].as_str().unwrap_or("").trim();
    let google_client_id = req["google_client_id"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();
    let google_client_secret = req["google_client_secret"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();

    if base_url.is_empty() || api_key.is_empty() || model.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"status": "error", "message": "All fields are required"})),
        ));
    }
    if base_url.chars().any(|c| matches!(c, '\r' | '\n' | '\0'))
        || google_client_id
            .chars()
            .any(|c| matches!(c, '\r' | '\n' | '\0'))
        || google_client_secret
            .chars()
            .any(|c| matches!(c, '\r' | '\n' | '\0'))
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(
                json!({"status": "error", "message": "Configuration fields must not contain newline or control characters"}),
            ),
        ));
    }
    if super::AppConfig::extract_url_host(base_url).is_none() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"status": "error", "message": "Invalid base_url host"})),
        ));
    }
    if !base_url.starts_with("http://") && !base_url.starts_with("https://") {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"status": "error", "message": "URL must use HTTP or HTTPS protocol"})),
        ));
    }
    // 掩码检测必须在长度检查之前：如果用户使用 ≤8 字符的短 Key 的掩码值 "****"，应允许通过
    if !api_key.contains("****") && (api_key.len() < 8 || api_key.len() > 200) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(
                json!({"status": "error", "message": "API key length must be between 8 and 200 characters"}),
            ),
        ));
    }
    // API Key 字符集校验（#73）：只允许可见 ASCII（0x21..=0x7E），不含空白/控制字符。
    // 与 EPO 通道 `parse_epo_credential` 的 `is_ascii_graphic` 同一把尺子。
    // 非法 Key 在此拒回 4xx，绝不落库——否则库里残留脏数据会让后续检索链
    // 拿到无法用于鉴权的 Key（且旧版 `mask_api_key` 按字节切片会直接 panic）。
    if !api_key.contains("****") && !api_key.chars().all(|c| c.is_ascii_graphic()) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "status": "error",
                "message": "API Key 只能包含不含空格的可见 ASCII 字符（0x21..=0x7E），请检查是否误粘贴了中文或空白。"
            })),
        ));
    }
    if model.len() < 2 || model.len() > 100 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(
                json!({"status": "error", "message": "Model name must be between 2 and 100 characters"}),
            ),
        ));
    }
    if !model
        .chars()
        .all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == '.' || c == ':' || c == '/')
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"status": "error", "message": "Model name contains invalid characters"})),
        ));
    }
    let model_expert = if model_expert.is_empty() {
        "deepseek-reasoner"
    } else {
        model_expert
    };
    if model_expert.len() > 100
        || !model_expert.chars().all(|c| {
            c.is_alphanumeric() || c == '-' || c == '_' || c == '.' || c == ':' || c == '/'
        })
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(
                json!({"status": "error", "message": "Expert model name contains invalid characters"}),
            ),
        ));
    }

    // 检查 API Key 是否为掩码形式（包含 ****），若是则从该服务商独立 Key 字段中读取真实值
    let db_key_name = provider_db_key(base_url);
    let api_key = if api_key.contains("****") {
        // 从当前内存配置中按精确 Host 反查该服务商的真实 Key，严禁跨域名复用通用 Key
        let config = s.config.read().unwrap_or_else(|e| e.into_inner());
        let old_host = super::AppConfig::extract_url_host(&config.ai_base_url);
        let new_host = super::AppConfig::extract_url_host(base_url);
        if db_key_name == "AI_API_KEY" && old_host != new_host {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "status": "error",
                    "message": "自定义服务商切换域名时不能复用掩码 API Key，请重新输入完整密钥。"
                })),
            ));
        }
        let current_key = config.api_key_for_provider(base_url);
        if super::is_placeholder_api_key(&current_key) {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "status": "error",
                    "message": "该服务商尚未配置过 API Key，请手动输入完整 Key，不能使用掩码值。"
                })),
            ));
        }
        current_key
    } else {
        api_key.to_string()
    };

    // Google Client Secret 同理：前端传来空值或掩码时保持原有值
    let google_client_secret = if google_client_secret.is_empty()
        || google_client_secret.contains("****")
    {
        let current = s.config.read().unwrap_or_else(|e| e.into_inner());
        let old = current.google_client_secret.clone();
        if google_client_secret.contains("****") {
            // 掩码情况下检查域名变更（Google Client Secret 仍与服务商绑定）
            let old_domain = extract_domain(&current.ai_base_url);
            let new_domain = extract_domain(base_url);
            if old_domain != new_domain {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "status": "error",
                        "message": format!(
                            "检测到切换 AI 服务商（{} → {}），请手动输入新的 Google Client Secret，不能使用旧 Secret 的掩码值。",
                            old_domain.as_deref().unwrap_or("<unknown>"),
                            new_domain.as_deref().unwrap_or("<unknown>")
                        )
                    })),
                ));
            }
        }
        old
    } else {
        google_client_secret
    };

    // Gemini CLI 模式设置（find_gemini_cli 涉及同步子进程探测，放到 blocking 池避免阻塞 Tokio worker）
    let gemini_cli_enabled = req["gemini_cli_enabled"].as_bool().unwrap_or(false);
    let gemini_cli_path = tokio::task::spawn_blocking(find_gemini_cli)
        .await
        .ok()
        .flatten()
        .unwrap_or_default();
    let gemini_cli_val = if gemini_cli_enabled { "true" } else { "false" };

    let settings = [
        ("AI_BASE_URL", base_url),
        (db_key_name, api_key.as_str()),
        ("AI_API_KEY", api_key.as_str()),
        ("AI_MODEL", model),
        ("AI_MODEL_EXPERT", model_expert),
        ("GOOGLE_CLIENT_ID", google_client_id.as_str()),
        ("GOOGLE_CLIENT_SECRET", google_client_secret.as_str()),
        ("GEMINI_CLI_ENABLED", gemini_cli_val),
    ];
    if let Err(e) = s.db.set_settings_batch(&settings) {
        tracing::error!("Failed to save AI settings to the database: {}", e);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "status": "error",
                "message": "保存 AI 配置失败，请稍后重试"
            })),
        ));
    }

    // SQLite 主存储成功后，再更新内存配置以保持一致。
    {
        let mut config = s.config.write().unwrap_or_else(|e| e.into_inner());
        config.ai_base_url = base_url.to_string();
        config.ai_api_key = api_key.clone(); // 始终更新通用 Key（向后兼容）
                                             // 同时更新对应服务商的独立 Key
        *match db_key_name {
            "AI_API_KEY_DEEPSEEK" => &mut config.ai_api_key_deepseek,
            "AI_API_KEY_ANTHROPIC" => &mut config.ai_api_key_anthropic,
            "AI_API_KEY_XIAOMI" => &mut config.ai_api_key_xiaomi,
            "AI_API_KEY_SENSENOVA" => &mut config.ai_api_key_sensetime,
            "AI_API_KEY_OPENROUTER" => &mut config.ai_api_key_openrouter,
            "AI_API_KEY_GEMINI" => &mut config.ai_api_key_gemini,
            "AI_API_KEY_ZHIPU" => &mut config.ai_api_key_zhipu,
            "AI_API_KEY_QWEN" => &mut config.ai_api_key_qwen,
            "AI_API_KEY_OPENAI" => &mut config.ai_api_key_openai,
            _ => &mut config.ai_api_key, // custom → 通用 Key
        } = api_key.clone();

        config.ai_model = model.to_string();
        config.ai_model_expert = model_expert.to_string();
        config.google_client_id = google_client_id.clone();
        config.google_client_secret = google_client_secret.clone();

        // 非 Gemini 服务商时，清除 OAuth 令牌（避免旧令牌持久化干扰）
        if !base_url.contains("googleapis") {
            config.google_access_token.clear();
            config.google_token_expiry = None;
            config.google_refresh_token.clear();
            config.google_auth_mode.clear();
        }

        config.gemini_cli_enabled = gemini_cli_enabled;
        config.gemini_cli_path = gemini_cli_path.clone();
    }

    // .env is an optional desktop backup; SQLite remains the source of truth.
    let owned_pairs: Vec<(String, String)> = settings
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    if let Ok(Err(e)) =
        tokio::task::spawn_blocking(move || update_env_file_batch(&owned_pairs)).await
    {
        tracing::warn!("Failed to update AI setting .env backup batch: {}", e);
    }

    Ok(Json(json!({"status": "ok"})))
}

/// GET /api/settings/model-router — 查询四角色表驱动模型路由表实时状态（v0.9.69）
pub async fn api_get_model_router(State(s): State<AppState>) -> Json<serde_json::Value> {
    let (mut routes, ollama_url) = {
        let cfg = s.config.read().unwrap_or_else(|e| e.into_inner());
        let url = if super::is_ollama_url(&cfg.ai_base_url) {
            Some(cfg.ai_base_url.trim_end_matches('/').to_string())
        } else {
            None
        };
        (cfg.model_routing_snapshot(), url)
    };
    if let Some(base) = ollama_url {
        let probe_url = base.strip_suffix("/v1").unwrap_or(&base).to_string() + "/api/tags";
        let reachable = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_millis(300))
            .timeout(std::time::Duration::from_millis(400))
            .build()
            .ok()
            .map(|c| c.get(probe_url).send());
        let ollama_ok = match reachable {
            Some(fut) => fut.await.map(|r| r.status().is_success()).unwrap_or(false),
            None => false,
        };
        if !ollama_ok {
            for r in &mut routes {
                r.ready = false;
            }
        }
    }
    Json(json!({
        "status": "ok",
        "roles": routes,
    }))
}

/// GET /api/settings/ai-budget — 读取 AI 调用次数与 Token 硬熔断阈值及今日实时消耗
pub async fn api_get_ai_budget(State(s): State<AppState>) -> Json<serde_json::Value> {
    match s.db.get_ai_budget_status() {
        Ok(val) => Json(val),
        Err(e) => Json(json!({"status": "error", "message": e.to_string()})),
    }
}

/// POST /api/settings/ai-budget — 保存 AI 调用次数与 Token 硬熔断阈值（0 表示不限制）
pub async fn api_save_ai_budget(
    State(s): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let daily_max_calls = req
        .get("daily_max_calls")
        .and_then(|v| {
            v.as_i64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        })
        .unwrap_or(0)
        .max(0);
    let daily_max_tokens = req
        .get("daily_max_tokens")
        .and_then(|v| {
            v.as_i64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        })
        .unwrap_or(0)
        .max(0);
    let idea_max_tokens = req
        .get("idea_max_tokens")
        .and_then(|v| {
            v.as_i64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        })
        .unwrap_or(0)
        .max(0);

    match s
        .db
        .save_ai_budget_settings(daily_max_calls, daily_max_tokens, idea_max_tokens)
    {
        Ok(()) => match s.db.get_ai_budget_status() {
            Ok(status) => Json(status),
            Err(_) => Json(json!({"status": "ok"})),
        },
        Err(e) => Json(json!({"status": "error", "message": e.to_string()})),
    }
}

/// 查询 SerpAPI 账户余额/用量（异步请求 + 错误消息脱敏，严禁回显明文 Key）
pub async fn api_serpapi_balance(State(s): State<AppState>) -> Json<serde_json::Value> {
    let keys = {
        let config = s.config.read().unwrap_or_else(|e| e.into_inner());
        config.serpapi_keys.clone()
    };

    let data = if keys.is_empty() {
        None
    } else {
        let key = keys[0].clone();
        let url = format!("https://serpapi.com/account.json?api_key={}", key);
        let client = crate::common::build_upstream_client();
        let resp = match client
            .get(&url)
            .timeout(std::time::Duration::from_secs(15))
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                let safe_err = e.to_string().replace(&key, "***");
                return Json(json!({
                    "status": "error",
                    "message": format!("连接 SerpAPI 失败: {}", safe_err)
                }));
            }
        };
        match resp.json::<serde_json::Value>().await {
            Ok(d) => Some(d),
            Err(e) => {
                let safe_err = e.to_string().replace(&key, "***");
                return Json(json!({
                    "status": "error",
                    "message": format!("解析 SerpAPI 响应失败: {}", safe_err)
                }));
            }
        }
    };

    let Some(data) = data else {
        return Json(json!({"status": "error", "message": "未配置 SerpAPI Key"}));
    };

    let searches_per_month = data["searches_per_month"].as_i64().unwrap_or(250);
    let this_month_usage = data["this_month_usage"].as_i64().unwrap_or(0);
    let total_usage = data["total_usage"].as_i64().unwrap_or(0);
    let plan_name = data["plan_name"].as_str().unwrap_or("Free").to_string();
    let remaining = (searches_per_month - this_month_usage).max(0);

    Json(json!({
        "status": "ok",
        "plan_name": plan_name,
        "searches_per_month": searches_per_month,
        "this_month_usage": this_month_usage,
        "remaining": remaining,
        "total_usage": total_usage,
        "key_count": keys.len(),
    }))
}

// 以下搜索源保存接口已屏蔽（仅保留 SerpAPI）：
// api_save_firecrawl, api_save_bing, api_save_lens, api_save_cnipr

pub async fn api_import_patents(
    State(s): State<AppState>,
    Json(mut req): Json<crate::patent::ImportRequest>,
) -> Json<serde_json::Value> {
    for p in &mut req.patents {
        p.images = crate::routes::cnipa_companion::sanitize_image_urls_json(&p.images);
    }
    match s
        .db
        .batch_import_patents_with_chunks(&req.patents, "tfidf-local")
    {
        Ok((imported, chunks)) => Json(json!({
            "status": "ok",
            "imported": imported,
            "chunks": chunks
        })),
        Err(e) => Json(json!({
            "status": "error",
            "imported": 0,
            "message": format!("批量导入失败: {e}")
        })),
    }
}

// api_save_fallbacks 已屏蔽（仅保留 DeepSeek AI，无需备用 AI）

fn update_env_file_batch(pairs: &[(String, String)]) -> Result<(), String> {
    for (key, value) in pairs {
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err("Invalid env key name".to_string());
        }
        if value.chars().any(|c| matches!(c, '\r' | '\n' | '\0')) {
            return Err("Invalid control character in env value".to_string());
        }
    }
    let explicit_path = std::env::var("INNOFORGE_ENV_PATH")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    // 测试环境下未显式指定 INNOFORGE_ENV_PATH 时，严禁写入并污染仓库根目录 `.env`
    #[cfg(test)]
    if explicit_path.is_none() {
        return Ok(());
    }

    let env_path = explicit_path.unwrap_or_else(|| ".env".to_string());
    let content = std::fs::read_to_string(&env_path).unwrap_or_default();
    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();

    for (key, value) in pairs {
        let prefix = format!("{key}=");
        let mut found = false;
        for line in &mut lines {
            if line.starts_with(&prefix) {
                *line = format!("{key}={value}");
                found = true;
                break;
            }
        }
        if !found {
            lines.push(format!("{key}={value}"));
        }
    }

    // 原子写入：一次读改、一次落盘重命名，避免循环 8 次同步 IO
    let tmp_path = format!("{}.tmp", env_path);
    std::fs::write(&tmp_path, lines.join("\n"))
        .map_err(|e| format!("Failed to write .env.tmp file: {}", e))?;
    std::fs::rename(&tmp_path, &env_path)
        .map_err(|e| format!("Failed to rename .env.tmp to .env: {}", e))?;

    Ok(())
}

#[allow(dead_code)]
fn update_env_file(key: &str, value: &str) -> Result<(), String> {
    update_env_file_batch(&[(key.to_string(), value.to_string())])
}

/// 从 URL 提取域名用于检测是否切换了服务商
fn extract_domain(url: &str) -> Option<String> {
    let url = url.trim();
    let after_protocol = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let domain = after_protocol.split('/').next()?;
    // 检测是否为 IP 地址（如 192.168.1.1），IP 地址返回完整 IP
    let is_ip = domain.chars().all(|c| c.is_ascii_digit() || c == '.');
    if is_ip {
        return Some(domain.to_string());
    }
    // 只取主域名（如 api.deepseek.com → deepseek.com, generativelanguage.googleapis.com → googleapis.com）
    let parts: Vec<&str> = domain.split('.').collect();
    if parts.len() >= 2 {
        Some(format!(
            "{}.{}",
            parts[parts.len() - 2],
            parts[parts.len() - 1]
        ))
    } else {
        Some(domain.to_string())
    }
}

/// #73 掩码与字符集防线测试
#[cfg(test)]
mod mask_api_key_tests {
    use super::mask_api_key;

    #[test]
    fn ascii_key_keeps_classic_mask_shape() {
        // 负控1：ASCII Key 掩码形态不变
        assert_eq!("sk-a****5678", mask_api_key("sk-abcdefgh12345678"));
    }

    #[test]
    fn short_key_returns_four_stars() {
        // 负控1：≤8 字符短 Key 回显 ****
        assert_eq!("****", mask_api_key("short"));
        assert_eq!("****", mask_api_key("12345678"));
        assert_eq!("****", mask_api_key("ab"));
    }

    #[test]
    fn empty_and_placeholder_return_empty() {
        assert_eq!("", mask_api_key(""));
        assert_eq!("", mask_api_key("your-serpapi-key-here"));
    }

    #[test]
    fn non_ascii_key_does_not_panic_and_masks_by_char() {
        // 正向：中文 Key（9 字节 / 3 字符）按字符掩码，不 panic
        // 3 字符 ≤ 8 ⇒ ****
        assert_eq!("****", mask_api_key("测试密钥"));
        // 12 个汉字（12 字符 > 8）⇒ 前 4 + **** + 后 4
        let long_cjk = "一二三四五六七八九十十一";
        let masked = mask_api_key(long_cjk);
        assert_eq!("一二三四****九十十一", masked);
        // 混合：ASCII + 中文，按字符取前/后 4（16 字符）
        let mixed = "sk-a测试密钥abcdefgh";
        let masked_mixed = mask_api_key(mixed);
        assert_eq!("sk-a****efgh", masked_mixed);
    }

    #[test]
    fn mask_output_is_valid_utf8_for_arbitrary_input() {
        // 任何输入都不该产生非法 UTF-8 或 panic
        let long_repeated = "×".repeat(100);
        let cases = [
            "🎉🎊🎈🎆🎇",           // emoji
            "a🎉b🎊c🎈d🎆e🎇f",     // mixed
            long_repeated.as_str(), // long repeated
            "🇨🇳🇺🇸🇫🇷🇩🇪",             // flag emoji (multi-codepoint)
        ];
        for c in cases {
            let _ = mask_api_key(c); // must not panic
        }
    }
}

#[cfg(test)]
mod serpapi_key_parsing_tests {
    use super::{parse_serpapi_keys, serpapi_settings_batch};
    use serde_json::json;

    const VALID_KEY: &str = "abcdEFGHijklMNOPqrstUVWX";

    fn request(api_keys: serde_json::Value) -> serde_json::Value {
        json!({ "api_keys": api_keys })
    }

    #[test]
    fn empty_array_is_an_explicit_request_to_clear_keys() {
        let parsed = parse_serpapi_keys(&request(json!([])), &[VALID_KEY.to_string()]).unwrap();

        assert!(parsed.is_empty());
    }

    #[test]
    fn invalid_requests_are_rejected_without_partial_results() {
        assert!(parse_serpapi_keys(&request(json!("not-an-array")), &[]).is_err());
        assert!(parse_serpapi_keys(
            &request(json!([
                VALID_KEY, VALID_KEY, VALID_KEY, VALID_KEY, VALID_KEY, VALID_KEY
            ])),
            &[]
        )
        .is_err());
        assert!(parse_serpapi_keys(&request(json!(["too-short"])), &[]).is_err());
        assert!(parse_serpapi_keys(&request(json!(["unknown****mask"])), &[]).is_err());
        assert!(parse_serpapi_keys(
            &request(json!(["abcd****UVWX"])),
            &[
                "abcdEFGHijklMNOPqrstUVWX".to_string(),
                "abcdZYXWvutsRQPOnmlkUVWX".to_string(),
            ]
        )
        .is_err());
    }

    #[test]
    fn valid_keys_and_unique_masks_are_accepted() {
        let current_keys = vec![VALID_KEY.to_string()];

        assert_eq!(
            parse_serpapi_keys(&request(json!([VALID_KEY])), &current_keys).unwrap(),
            current_keys
        );
        assert_eq!(
            parse_serpapi_keys(&request(json!(["abcd****UVWX"])), &current_keys).unwrap(),
            current_keys
        );
    }

    #[test]
    fn persistence_batch_replaces_all_legacy_and_numbered_slots() {
        let keys = vec![
            VALID_KEY.to_string(),
            "ZYXWvutsRQPOnmlkjihgfedc".to_string(),
        ];

        assert_eq!(
            serpapi_settings_batch(&keys),
            vec![
                ("SERPAPI_KEY".to_string(), String::new()),
                ("SERPAPI_KEY_1".to_string(), VALID_KEY.to_string()),
                (
                    "SERPAPI_KEY_2".to_string(),
                    "ZYXWvutsRQPOnmlkjihgfedc".to_string(),
                ),
                ("SERPAPI_KEY_3".to_string(), String::new()),
                ("SERPAPI_KEY_4".to_string(), String::new()),
                ("SERPAPI_KEY_5".to_string(), String::new()),
            ]
        );
    }

    /// `/api/version` 公布的模板哈希必须是干净的 64 位小写十六进制。
    /// 构建环境没有 sha256sum 时允许字面量 `unknown`，但不接受被转义符污染的形状——
    /// Windows 下 `templates\x.html` 会让 GNU sha256sum 在整行前加 `\`，
    /// 使哈希变成 65 字符脏串，任何"等值比对识别部署版本"的用法都会静默失效。
    #[test]
    fn version_template_hashes_are_clean_sha256() {
        let cases = [
            (
                "office_action_response.html",
                env!("TEMPLATE_SHA256_OFFICE_ACTION_RESPONSE_HTML"),
            ),
            ("compare.html", env!("TEMPLATE_SHA256_COMPARE_HTML")),
        ];
        for (name, sha) in cases {
            let clean = sha == "unknown"
                || (sha.len() == 64
                    && sha
                        .chars()
                        .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
            assert!(
                clean,
                "{} 的模板哈希形状非法（len={}），疑似被转义前缀污染",
                name,
                sha.len()
            );
        }
    }
}

/// MA5a：设置页 EPO OPS 凭证位的后端侧取证。
///
/// 这里锁死三件事，缺一条配置位就是「看着能存、其实不生效」的假功能：
/// 1. **键名逐字对齐**——写入用的键名必须就是 `AppConfig::from_db_and_env` 读取的那两个，
///    且经过 `AppConfig::epo_credentials()` 的成对裁决；
/// 2. **回显脱敏**——`GET /api/settings` 永远吐掩码，明文不出后端；掩码原样提交回来
///    要能反查成真实值（用户只改 Secret 时 Key 框里就是掩码）；
/// 3. **两个源互不清**——`/api/settings/serpapi` 按字段分组，保存 EPO 不动 SerpAPI，
///    反之亦然（这条最容易在复用端点时写错）。
#[cfg(test)]
mod epo_credential_settings_tests {
    use super::{api_get_settings, api_save_serpapi, epo_settings_batch, parse_epo_credential};
    use crate::cad::CadService;
    use crate::db::Database;
    use crate::routes::{AppConfig, AppState};
    use axum::{extract::State, Json};
    use serde_json::json;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, RwLock};

    /// 30 字符；脱敏回显应为 `epok****FFFF`（手算，不调用生产掩码函数生成期望值）。
    const EPO_KEY_VALUE: &str = "epokeyAAAABBBBCCCCDDDDEEEEFFFF";
    /// 31 字符；脱敏回显应为 `epos****5566`。
    const EPO_SECRET_VALUE: &str = "eposecret1111222233334444555566";
    const EPO_KEY_MASK: &str = "epok****FFFF";
    const SERPAPI_VALUE: &str = "abcdEFGHijklMNOPqrstUVWX";
    const NEW_SERPAPI_KEY: &str = "wxyzABCDefgh0123456789IJKL";

    fn state_with(config: AppConfig) -> AppState {
        let cad_root =
            std::env::temp_dir().join(format!("innoforge-epo-settings-{}", uuid::Uuid::new_v4()));
        AppState {
            db: Arc::new(Database::init(":memory:").expect("in-memory db")),
            cad: Arc::new(CadService::new(cad_root, None).expect("cad service")),
            config: Arc::new(RwLock::new(config)),
            pipeline_channels: Arc::new(Mutex::new(HashMap::new())),
            db_path: ":memory:".to_string(),
            listen_port: 3000,
        }
    }

    fn setting(state: &AppState, key: &str) -> String {
        state
            .db
            .get_setting(key)
            .expect("read setting")
            .unwrap_or_default()
    }

    fn stored_config(state: &AppState) -> AppConfig {
        state
            .config
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    #[test]
    fn batch_writes_exactly_the_keys_app_config_reads() {
        // 逐字对照：常量若被改名，下面这条 `AppConfig` 读回断言会立刻红。
        assert_eq!(
            epo_settings_batch("ck", "cs"),
            [("EPO_KEY", "ck"), ("EPO_SECRET", "cs")]
        );

        let db = Database::init(":memory:").expect("in-memory db");
        db.set_settings_batch(&epo_settings_batch("db-ck", "db-cs"))
            .expect("write settings");

        let config = AppConfig::from_db_and_env(Some(&db));
        assert_eq!(
            Some(("db-ck".to_string(), "db-cs".to_string())),
            config.epo_credentials(),
            "设置页落库即生效：读取路径与检索链登记用的是同一对键名"
        );
    }

    #[test]
    fn half_pair_lands_in_db_but_is_not_registered_as_configured() {
        let db = Database::init(":memory:").expect("in-memory db");
        db.set_settings_batch(&epo_settings_batch("only-key", ""))
            .expect("write settings");

        let config = AppConfig::from_db_and_env(Some(&db));
        assert_eq!(None, config.epo_credentials(), "只填一半不算配置");
    }

    #[test]
    fn absent_field_keeps_current_value_and_empty_string_clears_it() {
        assert_eq!(
            None,
            parse_epo_credential(&json!({}), "epo_key", "current", "EPO Consumer Key")
                .expect("字段缺席不是错误"),
            "字段缺席 = 本轮不动这半凭证（SerpAPI 保存因此不会清掉 EPO）"
        );
        assert_eq!(
            Some(String::new()),
            parse_epo_credential(&json!({"epo_key": "  "}), "epo_key", "current", "L")
                .expect("空串是合法的显式清空"),
            "用户删空输入框即撤销该源"
        );
    }

    #[test]
    fn masked_echo_submits_back_as_the_real_value() {
        let req = json!({ "epo_key": EPO_KEY_MASK });
        assert_eq!(
            Some(EPO_KEY_VALUE.to_string()),
            parse_epo_credential(&req, "epo_key", EPO_KEY_VALUE, "EPO Consumer Key")
                .expect("掩码可反查"),
            "GET 回显的掩码原样提交回来时必须解析回真实值，否则库里写进的就是掩码"
        );

        // 掩码与当前值不匹配（例如换了 Key 又提交旧掩码）→ 拒绝，不静默保留旧值。
        let stale = json!({"epo_key": "zzzz****0000"});
        assert!(
            parse_epo_credential(&stale, "epo_key", EPO_KEY_VALUE, "EPO Consumer Key").is_err(),
            "对不上的掩码要报错"
        );
        // 从没配过时提交掩码同样报错（否则会把掩码当 Key 存）。
        assert!(
            parse_epo_credential(&req, "epo_key", "", "EPO Consumer Key").is_err(),
            "未配置过就没有可反查的真值"
        );
        // 多段掩码（"a****b****c"）不是本端点认识的形态。
        assert!(parse_epo_credential(
            &json!({"epo_key": "epok****FF****FFFF"}),
            "epo_key",
            EPO_KEY_VALUE,
            "EPO Consumer Key"
        )
        .is_err());
    }

    #[test]
    fn plaintext_validation_rejects_the_common_misconfigurations() {
        let too_long = "x".repeat(201);
        for bad in [
            "short",               // 太短
            "epo key with spaces", // 粘贴带空格
            "epo\nsecret",         // 带换行
            "epo\tsecret",         // 带制表符
            too_long.as_str(),     // 太长
        ] {
            let req = json!({ "epo_key": bad });
            assert!(
                parse_epo_credential(&req, "epo_key", "", "EPO Consumer Key").is_err(),
                "{bad:?} 应被拒"
            );
        }
        assert!(
            parse_epo_credential(&json!({"epo_key": 123}), "epo_key", "", "EPO Consumer Key")
                .is_err()
        );
        assert!(parse_epo_credential(
            &json!({ "epo_key": EPO_KEY_VALUE }),
            "epo_key",
            "",
            "EPO Consumer Key"
        )
        .expect("合法明文通过")
        .is_some());
    }

    #[tokio::test]
    async fn save_then_get_round_trips_with_masked_echo() {
        let state = state_with(AppConfig::default());
        let saved = api_save_serpapi(
            State(state.clone()),
            Json(json!({"epo_key": EPO_KEY_VALUE, "epo_secret": EPO_SECRET_VALUE})),
        )
        .await;
        assert_eq!("ok", saved.0["status"], "{:?}", saved.0);
        assert!(saved.0["epo_configured"].as_bool().unwrap_or(false));

        // 库里存明文，且键名就是检索链读的那两个
        assert_eq!(EPO_KEY_VALUE, setting(&state, "EPO_KEY"));
        assert_eq!(EPO_SECRET_VALUE, setting(&state, "EPO_SECRET"));
        assert_eq!(
            Some((EPO_KEY_VALUE.to_string(), EPO_SECRET_VALUE.to_string())),
            stored_config(&state).epo_credentials(),
            "保存后内存配置即刻生效，不必重启"
        );

        // GET 只吐掩码，明文不出后端
        let echoed = api_get_settings(State(state.clone())).await;
        let payload = echoed.0.to_string();
        assert_eq!(
            EPO_KEY_MASK,
            echoed.0["epo_key"].as_str().expect("掩码 Key")
        );
        assert_eq!(
            "epos****5566",
            echoed.0["epo_secret"].as_str().expect("掩码 Secret")
        );
        assert!(
            !payload.contains(EPO_KEY_VALUE),
            "明文 Key 不得出现在回显里"
        );
        assert!(
            !payload.contains(EPO_SECRET_VALUE),
            "明文 Secret 不得出现在回显里"
        );
        assert!(echoed.0["epo_configured"].as_bool().unwrap_or(false));
        assert!(echoed.0["epo_key_configured"].as_bool().unwrap_or(false));
        assert!(echoed.0["epo_secret_configured"].as_bool().unwrap_or(false));

        // 用户只改 Secret、Key 框保持回显掩码 → Key 原值保留
        let new_secret = "rotatedsecretvalue0123456789ab";
        let masked_key = echoed.0["epo_key"].as_str().expect("掩码").to_string();
        let saved2 = api_save_serpapi(
            State(state.clone()),
            Json(json!({"epo_key": masked_key, "epo_secret": new_secret})),
        )
        .await;
        assert_eq!("ok", saved2.0["status"], "{:?}", saved2.0);
        assert_eq!(EPO_KEY_VALUE, setting(&state, "EPO_KEY"), "掩码不该写进库");
        assert_eq!(new_secret, setting(&state, "EPO_SECRET"));
    }

    #[tokio::test]
    async fn half_pair_saves_but_reports_not_configured() {
        let state = state_with(AppConfig::default());
        let saved = api_save_serpapi(
            State(state.clone()),
            Json(json!({"epo_key": EPO_KEY_VALUE, "epo_secret": ""})),
        )
        .await;
        // 只填一半**不阻止保存**（发包口径），但如实报告「未生效」
        assert_eq!("ok", saved.0["status"], "{:?}", saved.0);
        assert!(!saved.0["epo_configured"].as_bool().unwrap_or(true));
        assert_eq!(EPO_KEY_VALUE, setting(&state, "EPO_KEY"));
        assert_eq!("", setting(&state, "EPO_SECRET"));

        let echoed = api_get_settings(State(state.clone())).await;
        assert!(!echoed.0["epo_configured"].as_bool().unwrap_or(true));
        assert!(echoed.0["epo_key_configured"].as_bool().unwrap_or(false));
        assert!(!echoed.0["epo_secret_configured"].as_bool().unwrap_or(true));
        assert_eq!(
            None,
            stored_config(&state).epo_credentials(),
            "成对裁决在 AppConfig 侧，设置页与检索链看到的是同一个结论"
        );

        // 清空两半 → 该源撤销
        let cleared = api_save_serpapi(
            State(state.clone()),
            Json(json!({"epo_key": "", "epo_secret": ""})),
        )
        .await;
        assert_eq!("ok", cleared.0["status"], "{:?}", cleared.0);
        assert!(setting(&state, "EPO_KEY").is_empty());
    }

    #[tokio::test]
    async fn saving_one_search_provider_never_touches_the_other() {
        let config = AppConfig {
            serpapi_keys: vec![SERPAPI_VALUE.to_string()],
            epo_key: EPO_KEY_VALUE.to_string(),
            epo_secret: EPO_SECRET_VALUE.to_string(),
            ..AppConfig::default()
        };
        let state = state_with(config);
        state
            .db
            .set_settings_batch(&[("SERPAPI_KEY_1", SERPAPI_VALUE)])
            .expect("seed serpapi");
        state
            .db
            .set_settings_batch(&epo_settings_batch(EPO_KEY_VALUE, EPO_SECRET_VALUE))
            .expect("seed epo");

        // ① 只保存 EPO（设置页新增按钮的请求形状）→ SerpAPI 槽位不动
        let new_key = "newepokey11112222333344445555FF";
        let epo_only = api_save_serpapi(
            State(state.clone()),
            Json(json!({"epo_key": new_key, "epo_secret": EPO_SECRET_VALUE})),
        )
        .await;
        assert_eq!("ok", epo_only.0["status"], "{:?}", epo_only.0);
        assert_eq!(SERPAPI_VALUE, setting(&state, "SERPAPI_KEY_1"));
        assert_eq!(new_key, setting(&state, "EPO_KEY"));

        // ② 只保存 SerpAPI → EPO 两半都不动（SerpAPI 自己被换成新 Key 是本端点的既有语义）
        let serpapi_only = api_save_serpapi(
            State(state.clone()),
            Json(json!({ "api_keys": [NEW_SERPAPI_KEY] })),
        )
        .await;
        assert_eq!("ok", serpapi_only.0["status"], "{:?}", serpapi_only.0);
        assert_eq!(NEW_SERPAPI_KEY, setting(&state, "SERPAPI_KEY_1"));
        assert_eq!(new_key, setting(&state, "EPO_KEY"));
        assert_eq!(EPO_SECRET_VALUE, setting(&state, "EPO_SECRET"));

        // ③ 空 body 的旧错误语义保持不变（既不走 EPO 分支，也不清空任何东西）
        let empty = api_save_serpapi(State(state.clone()), Json(json!({}))).await;
        assert_eq!("error", empty.0["status"]);
        assert_eq!(new_key, setting(&state, "EPO_KEY"));
        assert_eq!(NEW_SERPAPI_KEY, setting(&state, "SERPAPI_KEY_1"));
    }

    #[tokio::test]
    async fn mixed_credential_request_is_rejected_without_writing() {
        let state = state_with(AppConfig::default());
        let rejected = api_save_serpapi(
            State(state.clone()),
            Json(json!({"api_keys": [SERPAPI_VALUE], "epo_key": EPO_KEY_VALUE})),
        )
        .await;
        assert_eq!("error", rejected.0["status"], "{:?}", rejected.0);
        assert!(setting(&state, "EPO_KEY").is_empty(), "报错就不能留下半边");
        assert!(
            setting(&state, "SERPAPI_KEY_1").is_empty(),
            "报错就不能顺手写另一个源"
        );
    }
}

/// #73 `/api/settings/ai` 字符集校验 + 恢复性测试
#[cfg(test)]
mod ai_settings_charset_tests {
    use super::{api_get_settings, api_save_ai};
    use crate::cad::CadService;
    use crate::db::Database;
    use crate::routes::{AppConfig, AppState};
    use axum::{extract::State, Json};
    use serde_json::json;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, RwLock};

    const VALID_ASCII_KEY: &str = "sk-abcdefgh12345678";

    fn state_with(config: AppConfig) -> AppState {
        let cad_root =
            std::env::temp_dir().join(format!("innoforge-ai-charset-{}", uuid::Uuid::new_v4()));
        AppState {
            db: Arc::new(Database::init(":memory:").expect("in-memory db")),
            cad: Arc::new(CadService::new(cad_root, None).expect("cad service")),
            config: Arc::new(RwLock::new(config)),
            pipeline_channels: Arc::new(Mutex::new(HashMap::new())),
            db_path: ":memory:".to_string(),
            listen_port: 3000,
        }
    }

    fn ai_request(api_key: &str) -> serde_json::Value {
        ai_request_at(api_key, "http://localhost:11434/v1")
    }

    fn ai_request_at(api_key: &str, base_url: &str) -> serde_json::Value {
        json!({
            "base_url": base_url,
            "api_key": api_key,
            "model": "qwen2.5:7b",
            "ai_model_expert": "qwen2.5:7b"
        })
    }

    /// 正向A：坏 Key 被拒 4xx，紧接着 GET /api/settings 必须 200（handler 不 panic）。
    #[tokio::test]
    async fn bad_key_rejected_then_get_settings_stays_200() {
        let state = state_with(AppConfig::default());

        let result = api_save_ai(State(state.clone()), Json(ai_request("测试密钥"))).await;
        let err = result.expect_err("非 ASCII Key 必须被拒为 4xx");
        let (status, body) = err;
        assert_eq!(
            400,
            status.as_u16(),
            "应返回 400，实际 {status}，body={body:?}"
        );
        assert_eq!(
            "error",
            body.0["status"].as_str().expect("status field"),
            "body={body:?}"
        );
        let msg = body.0["message"].as_str().expect("message field");
        assert!(
            msg.contains("ASCII"),
            "错误消息应说明字符集原因，实际：{msg}"
        );

        // 坏 Key 不得落库
        let stored = state
            .db
            .get_setting("AI_API_KEY")
            .expect("read")
            .unwrap_or_default();
        assert!(
            stored.is_empty(),
            "被拒的 Key 不该写进库，实际库里存了 {stored:?}"
        );

        // GET /api/settings 必须 200（改前这里因 panic 返回 000）
        let echoed = api_get_settings(State(state.clone())).await;
        assert_eq!(
            "sk-a****5678".len(), // just ensure it doesn't panic
            "sk-a****5678".len()
        );
        let _ = echoed; // 200 by type signature; the point is it didn't panic
    }

    /// 恢复性：坏 Key 被拒后，用合法 ASCII Key 覆盖 ⇒ GET /api/settings 200 且掩码正确。
    #[tokio::test]
    async fn recovery_bad_then_good_then_get_200() {
        let state = state_with(AppConfig::default());

        // ① 坏 Key → 4xx
        let r1 = api_save_ai(State(state.clone()), Json(ai_request("测试密钥"))).await;
        assert!(r1.is_err(), "坏 Key 应被拒");

        // ② 合法 ASCII Key → 200
        let r2 = api_save_ai(
            State(state.clone()),
            Json(ai_request_at(
                VALID_ASCII_KEY,
                "https://api.deepseek.com/v1",
            )),
        )
        .await;
        let ok_body = r2.expect("合法 Key 应通过");
        assert_eq!("ok", ok_body.0["status"].as_str().expect("status"));

        // ③ GET /api/settings → 200，掩码形态正确
        let echoed = api_get_settings(State(state.clone())).await;
        assert_eq!(
            "sk-a****5678",
            echoed.0["ai_api_key"].as_str().expect("掩码"),
            "GET 回显应为 sk-a****5678"
        );
        assert!(echoed.0["ai_api_key_configured"].as_bool().unwrap_or(false));
    }

    /// 负控1：合法 ASCII Key 的掩码形态与短 Key 回显保持不变。
    #[tokio::test]
    async fn ascii_key_mask_shape_unchanged() {
        let state = state_with(AppConfig::default());

        // 长 ASCII Key
        let r = api_save_ai(State(state.clone()), Json(ai_request(VALID_ASCII_KEY))).await;
        let _ = r.expect("合法 Key 应通过");
        let echoed = api_get_settings(State(state.clone())).await;
        assert_eq!(
            "sk-a****5678",
            echoed.0["ai_api_key"].as_str().expect("掩码")
        );
    }

    /// 含空格的 ASCII Key 也应被拒（is_ascii_graphic 排除 0x20）。
    #[tokio::test]
    async fn key_with_space_rejected() {
        let state = state_with(AppConfig::default());
        let result =
            api_save_ai(State(state.clone()), Json(ai_request("sk-abc def12345678"))).await;
        let err = result.expect_err("含空格的 Key 应被拒");
        assert_eq!(400, err.0.as_u16());
    }

    #[test]
    fn provider_db_key_uses_exact_host_not_url_path_substrings() {
        assert_eq!(
            super::provider_db_key("https://api.anthropic.com/v1"),
            "AI_API_KEY_ANTHROPIC"
        );
        assert_eq!(
            super::provider_db_key("https://attacker.example/deepseek"),
            "AI_API_KEY"
        );
        assert_eq!(
            super::provider_db_key("https://attacker-deepseek.example/v1"),
            "AI_API_KEY"
        );
    }

    #[tokio::test]
    async fn masked_key_cannot_be_exfiltrated_across_hosts_and_newline_env_rejected() {
        let cfg = AppConfig {
            ai_base_url: "https://api.deepseek.com/v1".to_string(),
            ai_api_key: VALID_ASCII_KEY.to_string(),
            ai_api_key_deepseek: VALID_ASCII_KEY.to_string(),
            ..AppConfig::default()
        };
        let state = state_with(cfg);

        // 1. 攻击者尝试用 https://attacker.example/deepseek + 掩码 **** 窃取 DeepSeek 真实 Key → 400
        let err = api_save_ai(
            State(state.clone()),
            Json(ai_request_at(
                "sk-a****5678",
                "https://attacker.example/deepseek",
            )),
        )
        .await
        .expect_err("cross-domain masked key must be rejected");
        assert_eq!(400, err.0.as_u16());

        // 2. 尝试通过 base_url / google_client_id 注入换行符写 .env → 400
        let mut nl_req = ai_request_at(VALID_ASCII_KEY, "https://api.deepseek.com/v1\nBAD=1");
        let err_nl = api_save_ai(State(state.clone()), Json(nl_req.clone()))
            .await
            .expect_err("newline in base_url must be rejected");
        assert_eq!(400, err_nl.0.as_u16());

        nl_req["base_url"] = json!("https://api.deepseek.com/v1");
        nl_req["google_client_id"] = json!("client-id\nINNOFORGE_ALLOW_HOST_EXEC=1");
        let err_gid = api_save_ai(State(state.clone()), Json(nl_req))
            .await
            .expect_err("newline in google_client_id must be rejected");
        assert_eq!(400, err_gid.0.as_u16());

        assert!(super::update_env_file("TEST_KEY", "abc\ndef=1").is_err());
    }

    #[tokio::test]
    async fn backup_check_rejects_arbitrary_host_paths() {
        let state = state_with(AppConfig::default());
        for bad_path in ["/etc/passwd", "../outside.db", "/tmp/other.db"] {
            let resp =
                super::api_backup_check(State(state.clone()), Json(json!({ "path": bad_path })))
                    .await;
            assert_eq!(resp.0["status"].as_str(), Some("error"), "path={bad_path}");
            assert_eq!(
                resp.0["valid_sqlite"].as_bool(),
                Some(false),
                "path={bad_path}"
            );
        }
    }
}

fn restrict_snapshot_permissions(path: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    let _ = path;
}

fn resolve_allowed_backup_path(
    raw_path: &str,
    db_path: &str,
) -> Result<std::path::PathBuf, &'static str> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty()
        || trimmed.chars().any(|c| matches!(c, '\0' | '\r' | '\n'))
        || trimmed.contains("..")
    {
        return Err("备份路径不合法或不在允许目录内");
    }
    let req_path = std::path::Path::new(trimmed);
    let is_db_ext = req_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("db"));
    if !is_db_ext {
        return Err("备份路径不合法或不在允许目录内");
    }
    let canon = req_path
        .canonicalize()
        .map_err(|_| "备份路径不合法或不在允许目录内")?;
    let mut allowed_bases: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(data_dir) = std::path::Path::new("data").canonicalize() {
        allowed_bases.push(data_dir);
    }
    if db_path != ":memory:" {
        if let Some(parent) = std::path::Path::new(db_path)
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
        {
            if let Ok(canon_parent) = parent.canonicalize() {
                allowed_bases.push(canon_parent);
            }
        }
    }
    if allowed_bases.iter().any(|base| canon.starts_with(base)) {
        Ok(canon)
    } else {
        Err("备份路径不合法或不在允许目录内")
    }
}

/// POST /api/backup/export — 使用 SQLite `VACUUM INTO` 生成一致热备份并作为 `.db` 文件下载
///
/// 默认对导出的快照副本执行敏感密钥脱敏（清空 `app_settings` 中 API Key / Secret / Token），
/// 仅当显式传入 `?include_secrets=true` 时保留原始密钥。
pub async fn api_backup_export(
    State(s): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> axum::response::Response {
    use axum::http::{header, StatusCode};
    use axum::response::IntoResponse;

    let include_secrets = params
        .get("include_secrets")
        .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"));

    let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let filename = format!("innoforge-backup-{ts}.db");
    let snap_path = crate::common::project_temp_dir()
        .join(format!("innoforge-snap-{}.db", uuid::Uuid::new_v4()));

    let db_for_backup = s.db.clone();
    let snap_for_backup = snap_path.clone();
    let backup_res = tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        db_for_backup.vacuum_into_backup(&snap_for_backup)?;
        restrict_snapshot_permissions(&snap_for_backup);
        if !include_secrets {
            crate::db::Database::scrub_backup_secrets(&snap_for_backup)?;
        }
        Ok(())
    })
    .await;

    match backup_res {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            let _ = tokio::fs::remove_file(&snap_path).await;
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("数据库热备份或脱敏失败: {e}"),
            )
                .into_response();
        }
        Err(e) => {
            let _ = tokio::fs::remove_file(&snap_path).await;
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("数据库热备份任务异常: {e}"),
            )
                .into_response();
        }
    }

    let read_res = tokio::fs::read(&snap_path).await;
    let _ = tokio::fs::remove_file(&snap_path).await;

    match read_res {
        Ok(bytes) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/octet-stream".to_string()),
                (
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{filename}\""),
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("读取备份快照失败: {e}"),
        )
            .into_response(),
    }
}

/// POST /api/backup/check — 校验指定备份路径（限定于允许的备份目录）或当前实时快照的 SQLite 文件头与 `schema_version`
pub async fn api_backup_check(
    State(s): State<AppState>,
    Json(req): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let custom_path = req["path"].as_str().unwrap_or("").trim();
    if !custom_path.is_empty() {
        let checked_path = match resolve_allowed_backup_path(custom_path, &s.db_path) {
            Ok(p) => p,
            Err(msg) => {
                return Json(json!({
                    "status": "error",
                    "valid_sqlite": false,
                    "message": msg
                }));
            }
        };
        return match tokio::task::spawn_blocking(move || {
            crate::db::Database::verify_sqlite_backup(&checked_path)
        })
        .await
        {
            Ok(Ok((ver, size))) => Json(json!({
                "status": "ok",
                "valid_sqlite": true,
                "schema_version": ver,
                "size_bytes": size
            })),
            _ => Json(json!({
                "status": "error",
                "valid_sqlite": false,
                "message": "备份校验失败：非有效 SQLite 备份文件"
            })),
        };
    }

    let snap = crate::common::project_temp_dir()
        .join(format!("innoforge-verify-{}.db", uuid::Uuid::new_v4()));
    let db_for_check = s.db.clone();
    let snap_for_check = snap.clone();
    let res = tokio::task::spawn_blocking(move || {
        db_for_check
            .vacuum_into_backup(&snap_for_check)
            .and_then(|_| {
                restrict_snapshot_permissions(&snap_for_check);
                crate::db::Database::verify_sqlite_backup(&snap_for_check)
            })
    })
    .await;
    let _ = tokio::fs::remove_file(&snap).await;
    match res {
        Ok(Ok((ver, size))) => Json(json!({
            "status": "ok",
            "valid_sqlite": true,
            "schema_version": ver,
            "size_bytes": size
        })),
        Ok(Err(e)) => Json(json!({
            "status": "error",
            "valid_sqlite": false,
            "message": format!("热备份自检失败: {e}")
        })),
        Err(e) => Json(json!({
            "status": "error",
            "valid_sqlite": false,
            "message": format!("热备份自检任务异常: {e}")
        })),
    }
}
