//! AI 多模型容灾客户端核心 / Core AI client with multi-provider failover

use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{Duration, Instant};

const QUOTA_COOLDOWN_SECS: u64 = 180;

static QUOTA_COOLDOWN_MAP: OnceLock<RwLock<HashMap<String, Instant>>> = OnceLock::new();

fn quota_cooldown_store() -> &'static RwLock<HashMap<String, Instant>> {
    QUOTA_COOLDOWN_MAP.get_or_init(|| RwLock::new(HashMap::new()))
}

/// 分级超时策略 / Graded timeout strategy
///
/// 不同 AI 操作使用不同超时上限：
/// - CHAT: 60s — 交互型聊天
/// - ANALYSIS: 180s — OA 分析等大上下文场景
/// - ENRICHMENT: 300s — 批量处理与增强
///
/// Each AI operation tier has its own ceiling:
/// - CHAT: 60s for interactive chat
/// - ANALYSIS: 180s for large-context OA analysis
/// - ENRICHMENT: 300s for batch / enrichment tasks
pub mod timeouts {
    use std::time::Duration;

    /// 聊天 / Chat & discussion
    pub const CHAT: Duration = Duration::from_secs(60);

    /// 分析 / Patent analysis, idea analysis
    pub const ANALYSIS: Duration = Duration::from_secs(180);

    /// 增强处理 / Enrichment, batch processing, office action
    #[allow(dead_code)] // 公共 API 常量，供外部使用
    pub const ENRICHMENT: Duration = Duration::from_secs(300);
}

// 向后兼容别名 / Backward-compatible alias for existing callers
fn provider_http_timeout_secs() -> u64 {
    std::env::var("INNOFORGE_AI_HTTP_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300) // = timeouts::ENRICHMENT (300s)
}

/// M2-A（基线失败 #1）：OA 分析/流式路径的 HTTP 超时，可经
/// `INNOFORGE_AI_ANALYSIS_TIMEOUT_SECS` 覆盖（默认 180s = `timeouts::ANALYSIS`，
/// 常量本身不动——`with_analysis_timeout` 的既有语义保持）。
pub fn analysis_http_timeout_secs() -> u64 {
    std::env::var("INNOFORGE_AI_ANALYSIS_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(180) // = timeouts::ANALYSIS
}

/// M2-A：流式「首 token 超时」——thinking 模型首个可见片段可能远超 180s，
/// 不能把慢思考当总超时掐死。默认 300s，`INNOFORGE_AI_FIRST_TOKEN_TIMEOUT_SECS` 覆盖。
/// 超时必须以 `[ERROR]` 事件可见，不许静默结束（M1 基线：0 chunk + 0 error）。
pub fn stream_first_token_timeout_secs() -> u64 {
    std::env::var("INNOFORGE_AI_FIRST_TOKEN_TIMEOUT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300)
}
const PROVIDER_MAX_RETRIES: usize = 3;

/// AI 提供者模式 / AI provider operation mode.
#[derive(Debug, Clone, PartialEq)]
pub enum AiProviderMode {
    /// Standard HTTP-based AI provider (e.g. DeepSeek, OpenAI)
    Http,
    /// Anthropic Messages API (different auth, request format, streaming)
    AnthropicApi,
    /// Use Gemini CLI subprocess (bypasses API key / scope issues)
    GeminiCli,
}

/// 单个 AI 服务商端点 / A single AI provider endpoint.
#[derive(Clone)]
pub(super) struct AiProvider {
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

/// AI 调用用量信息 / Usage info from a single AI call.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiUsageInfo {
    pub input_tokens: i64,
    pub output_tokens: i64,
}

/// AI client with automatic failover across multiple providers.
#[derive(Clone)]
pub struct AiClient {
    /// 与主通道匹配的 HTTP 客户端（本地走 `.no_proxy()`，云端走系统代理）
    pub(super) local_client: Client,
    pub(super) cloud_client: Client,
    pub(super) primary: AiProvider,
    pub(super) fallbacks: Vec<AiProvider>,
    /// Provider mode: HTTP (default) or Gemini CLI subprocess
    pub provider_mode: AiProviderMode,
    /// Path to the Gemini CLI executable (e.g. gemini.cmd)
    pub gemini_cli_path: Option<String>,
    /// 当前生效的超时时间 / Current effective timeout duration
    pub(super) timeout: Duration,
    /// 最近一次 AI 调用的用量信息（用于成本记录）
    pub(super) last_usage: Arc<RwLock<Option<AiUsageInfo>>>,
}

#[derive(Serialize)]
pub(super) struct ChatRequest {
    /// 最大输出 token 数。None 时不发送该字段，由 API 使用默认值。
    /// 推理模型（如 glm-5.2、deepseek-reasoner）需要较大值，
    /// 否则推理过程耗尽 token 额度后 content 为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    pub model: String,
    pub messages: Vec<Message>,
    pub temperature: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Deserialize, Debug)]
struct ResponseMessage {
    content: Option<String>,
    /// DeepSeek v4-flash 将可见输出放在 reasoning_content 而非 content。
    /// DeepSeek v4-flash places visible output in reasoning_content instead of content.
    reasoning_content: Option<String>,
    /// 捕获未知字段 / Catch unknown fields.
    ///
    /// 当新 Provider 使用非标准字段传输内容时（如 future_provider.output_text），
    /// 不会静默丢失数据，而是被记录到日志中供排查。
    /// When a new Provider uses non-standard fields, data won't be silently lost.
    #[serde(flatten)]
    _unknown: std::collections::HashMap<String, serde_json::Value>,
}

// Flexible response parser for different AI providers
#[derive(Deserialize)]
struct ChatResponse {
    choices: Option<Vec<Choice>>,
    data: Option<Value>,    // Zhipu format
    result: Option<String>, // Some providers use this
    error: Option<Value>,   // Provider error object (e.g. {"message": "..."})
}

#[derive(Deserialize)]
struct Choice {
    message: Option<ResponseMessage>,
    delta: Option<ResponseMessage>, // Streaming format
}

pub(crate) fn extract_chat_content(raw_text: &str) -> String {
    if let Ok(resp) = serde_json::from_str::<ChatResponse>(raw_text) {
        // 先从 choices 中提取正常内容
        if let Some(choices) = resp.choices {
            let mut all_empty = true;
            for choice in &choices {
                if let Some(content) = choice
                    .message
                    .as_ref()
                    .and_then(|message| {
                        // 优先取 content；若为 None/空，尝试 reasoning_content（DeepSeek）
                        message
                            .content
                            .as_ref()
                            .filter(|c| !c.is_empty())
                            .or_else(|| {
                                message.reasoning_content.as_ref().filter(|c| !c.is_empty())
                            })
                    })
                    .or_else(|| {
                        choice.delta.as_ref().and_then(|delta| {
                            delta
                                .content
                                .as_ref()
                                .filter(|c| !c.is_empty())
                                .or_else(|| {
                                    delta.reasoning_content.as_ref().filter(|c| !c.is_empty())
                                })
                        })
                    })
                {
                    all_empty = false;
                    if !content.is_empty() {
                        return content.clone();
                    }
                }
            }
            // choices 存在但全为空 → 尝试提取 error 中的错误信息
            if all_empty && !choices.is_empty() {
                if let Some(err) = &resp.error {
                    if let Some(msg) = err["message"].as_str() {
                        return format!("AI 错误：{}", msg);
                    }
                }
            }
        }

        if let Some(data) = resp.data {
            if let Some(content) = extract_content_from_data(&data) {
                return content;
            }
        }

        if let Some(result) = resp.result {
            return result;
        }

        // ChatResponse 解析成功但无内容 → 检查 error 字段
        if let Some(err) = &resp.error {
            if let Some(msg) = err["message"].as_str() {
                return format!("AI 错误：{}", msg);
            }
        }
    }

    if let Ok(json) = serde_json::from_str::<Value>(raw_text) {
        if let Some(content) = extract_content_from_data(&json) {
            return content;
        }
        if let Some(err) = json["error"]["message"].as_str() {
            return format!("AI 错误：{}", err);
        }
        if let Some(msg) = json["msg"].as_str() {
            return format!("AI 错误：{}", msg);
        }
        // Handle array response: [{"error": {"message": "...", ...}}]
        if let Some(arr) = json.as_array() {
            for item in arr {
                if let Some(err) = item["error"]["message"].as_str() {
                    return format!("AI 错误：{}", err);
                }
            }
        }
    }

    format!(
        "AI 响应解析失败，原始响应：{}",
        raw_text.chars().take(200).collect::<String>()
    )
}

/// 从 AI 响应原文中提取 token 用量信息。
/// 兼容 OpenAI 兼容格式（usage.input_tokens / usage.output_tokens）
/// 和 Anthropic 格式（usage.input_tokens / usage.output_tokens）。
/// 解析失败时返回 None，不影响主流程。
pub(crate) fn extract_usage(raw_text: &str) -> Option<AiUsageInfo> {
    // 优先从 JSON 解析 usage 块
    // 直接 JSON 解析 usage 块
    if let Ok(json) = serde_json::from_str::<Value>(raw_text) {
        if let Some(usage) = json.get("usage") {
            let input = usage
                .get("input_tokens")
                .and_then(|v| v.as_i64())
                .or(usage.get("prompt_tokens").and_then(|v| v.as_i64()))
                .unwrap_or(0);
            let output = usage
                .get("output_tokens")
                .and_then(|v| v.as_i64())
                .or(usage.get("completion_tokens").and_then(|v| v.as_i64()))
                .unwrap_or(0);
            if input > 0 || output > 0 {
                return Some(AiUsageInfo {
                    input_tokens: input,
                    output_tokens: output,
                });
            }
        }
    }

    None
}

/// Safely truncate a UTF-8 string to at most `max_bytes` bytes
/// without splitting multi-byte characters.
pub fn safe_truncate(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) && end > 0 {
        end -= 1;
    }
    &s[..end]
}

/// 数据用途截断：超限时把「已截断」这件事显式写进文本，避免静默丢失。
///
/// 与 [`safe_truncate`] / [`safe_truncate_chars`] 的分工：
/// - 显示、日志、错误消息等**展示用途**用 `safe_truncate*`，截断后无需告知读者；
/// - 任何**要交给 AI 的数据**（prompt 拼装）必须用本函数，
///   超限时会在末尾追加「原文共 N 字符、实际送入 M 字符」的说明，
///   让模型知道材料不完整，而不是默认自己拿到了全文（AGENTS.md §2.5）。
pub fn truncate_for_ai(s: &str, max_chars: usize) -> String {
    let total = s.chars().count();
    if total <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars).collect();
    out.push_str(&format!(
        "\n\n【数据完整性提示：本段原文共 {total} 个字符，受单次 AI 调用上下文限制，此处只送入前 {max_chars} 个字符，其余 {} 个字符未包含。凡涉及被省略内容的问题，请明确说明材料不完整，禁止推测或补全。】",
        total - max_chars
    ));
    out
}

/// 内部转述专用截断变体：用于角色间辩论稿的截断（非用户上传材料）。
///
/// 与 [`truncate_for_ai`] 的区别：提示语明确标注「系统内部转述」，
/// 禁止模型在结论中出现「材料不完整」「材料存在多处截断」等措辞，
/// 避免用户误以为自己上传的 PDF 没被识别全（AGENTS.md §2.5）。
///
/// - `label`：标注本段来自哪一方的发言（如「审查员立论」「代理师反驳」）。
/// - 用户上传材料路径（my_patent／oa_text／refs）**不得**使用本函数。
pub fn truncate_for_ai_internal(s: &str, max_chars: usize, label: &str) -> String {
    let total = s.chars().count();
    if total <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars).collect();
    out.push_str(&format!(
        "\n\n【以下为{label}的发言节选（系统内部转述，非用户提交的原始材料）。本段完整版共 {total} 个字符，此处送入前 {max_chars} 个字符，其余 {} 个字符未包含。不得据此推断用户提交的原始材料存在问题，也不得在结论中使用「材料截断」「材料缺失」等表述。】",
        total - max_chars
    ));
    out
}

/// Safely truncate a UTF-8 string to at most `max_chars` characters.
/// Kept for compatibility with existing library consumers; OA request paths
/// use explicit capacity validation instead of truncating user-provided data.
#[allow(dead_code)]
pub fn safe_truncate_chars(s: &str, max_chars: usize) -> &str {
    if s.chars().count() <= max_chars {
        return s;
    }
    let mut byte_pos = 0;
    let mut char_count = 0;
    for (i, _) in s.char_indices() {
        if char_count >= max_chars {
            break;
        }
        byte_pos = i;
        char_count += 1;
    }
    if char_count >= max_chars {
        &s[..byte_pos]
    } else {
        s
    }
}

// OA request limits are measured in Unicode scalar values, never UTF-8 bytes.
// These are explicit capacity guards; callers return the resulting error instead
// of silently dropping the tail of user-provided patent material.
pub(crate) const OA_DISCUSSION_ANALYSIS_MAX_CHARS: usize = 60_000;
pub(crate) const OA_DISCUSSION_HISTORY_MAX_CHARS: usize = 2_000_000; // 保存：允许完整持久化（用户讨论可达 1M+）
pub(crate) const OA_DISCUSSION_OA_MAX_CHARS: usize = 15_000;
pub(crate) const OA_RESPONSE_ANALYSIS_MAX_CHARS: usize = 600_000;
pub(crate) const OA_RESPONSE_DISCUSSION_MAX_CHARS: usize = 400_000;
pub(crate) const OA_RESPONSE_OA_MAX_CHARS: usize = 150_000;

pub(crate) fn oa_capacity_error(field: &str, value: &str, max_chars: usize) -> Option<String> {
    let actual_chars = value.chars().count();
    (actual_chars > max_chars).then(|| {
        format!(
            "[ERROR] OA_INPUT_TOO_LARGE field={field} actual_chars={actual_chars} max_chars={max_chars} \
             请缩短该字段后重试（按 Unicode 字符计数，未丢弃任何原文）。"
        )
    })
}

fn extract_content_from_data(data: &Value) -> Option<String> {
    if let Some(choices) = data["choices"].as_array() {
        for choice in choices {
            if let Some(content) = choice["message"]["content"].as_str() {
                return Some(content.to_string());
            }
            if let Some(content) = choice["delta"]["content"].as_str() {
                return Some(content.to_string());
            }
        }
    }

    if let Some(content) = data["data"]["content"].as_str() {
        return Some(content.to_string());
    }

    if let Some(content) = data["data"]["choices"][0]["message"]["content"].as_str() {
        return Some(content.to_string());
    }

    None
}

/// 规范化服务商模型名称：Google Gemini OpenAI 兼容接口的 `/models` 列表会返回
/// `models/gemini-...` 前缀，但 `/chat/completions` 若带该前缀或旧模型名易触发 404
/// `model is not found`，此处自动剥离 `models/` 前缀。
pub(crate) fn normalize_model_for_provider(base_url: &str, model: &str) -> String {
    let trimmed = model.trim();
    if base_url.to_ascii_lowercase().contains("googleapis") {
        trimmed
            .strip_prefix("models/")
            .unwrap_or(trimmed)
            .to_string()
    } else {
        trimmed.to_string()
    }
}

/// 判断是否为本机 AI 端点（Ollama / 本机网关）。
/// 仅本机端点启用 `.no_proxy()` 以防系统代理劫持 localhost；
/// 云端端点（如 Google Gemini、OpenAI、OpenRouter）尊重系统/环境变量代理。
pub(super) fn is_local_ai_host(base_url: &str) -> bool {
    let lower = base_url.to_ascii_lowercase();
    lower.contains("://localhost") || lower.contains("://127.0.0.1") || lower.contains("://[::1]")
}

fn build_http_client_with_proxy(no_proxy: bool, timeout: Duration, pooled: bool) -> Client {
    let mut builder = Client::builder().timeout(timeout);
    if pooled {
        builder = builder
            .pool_max_idle_per_host(2)
            .pool_idle_timeout(Duration::from_secs(90));
    }
    if no_proxy {
        builder = builder.no_proxy();
    }
    builder
        // issue #55 同族：兜底禁止静默退回无超时客户端，builder 失败属进程级故障（TLS 后端初始化）。
        .expect_or_build()
}

pub(super) fn build_ai_http_client(base_url: &str, timeout: Duration, pooled: bool) -> Client {
    build_http_client_with_proxy(is_local_ai_host(base_url), timeout, pooled)
}

trait ClientBuilderExt {
    fn expect_or_build(self) -> Client;
}

impl ClientBuilderExt for reqwest::ClientBuilder {
    fn expect_or_build(self) -> Client {
        self.build().expect(
            "AI 上游客户端构建失败（TLS 后端初始化）——禁止静默退回无超时客户端，见 issue #55",
        )
    }
}

impl AiClient {
    pub(super) fn http_client_for(&self, base_url: &str) -> &Client {
        if is_local_ai_host(base_url) {
            &self.local_client
        } else {
            &self.cloud_client
        }
    }

    pub(super) fn same_provider_host(a: &str, b: &str) -> bool {
        let host_a = reqwest::Url::parse(a.trim())
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()));
        let host_b = reqwest::Url::parse(b.trim())
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()));
        matches!((host_a, host_b), (Some(ha), Some(hb)) if ha == hb)
    }

    fn apply_model_override(provider: &AiProvider, model_override: Option<&str>) -> AiProvider {
        if let Some(model) = model_override {
            let m = normalize_model_for_provider(&provider.base_url, model);
            if !m.is_empty() {
                let mut p = provider.clone();
                p.model = m;
                return p;
            }
        }
        provider.clone()
    }

    /// Create from explicit config values (preferred).
    pub fn with_config(base_url: &str, api_key: &str, model: &str) -> Self {
        let normalized_model = normalize_model_for_provider(base_url, model);
        let timeout = Duration::from_secs(provider_http_timeout_secs());
        Self {
            local_client: build_http_client_with_proxy(true, timeout, false),
            cloud_client: build_http_client_with_proxy(false, timeout, false),
            primary: AiProvider {
                name: "primary".to_string(),
                base_url: base_url.to_string(),
                api_key: api_key.to_string(),
                model: normalized_model,
            },
            fallbacks: Vec::new(),
            provider_mode: AiProviderMode::Http,
            gemini_cli_path: None,
            timeout,
            last_usage: Arc::new(RwLock::new(None)),
        }
    }

    /// Create a new AiClient with a shorter timeout (for interactive chat).
    /// Shorthand for `clone_with_timeout(timeouts::CHAT)`.
    pub fn with_chat_timeout(&self) -> Self {
        self.clone_with_timeout(timeouts::CHAT)
    }

    /// Create a new AiClient with analysis timeout (for patent/idea analysis).
    /// M2 审查 P1-4：接 `INNOFORGE_AI_ANALYSIS_TIMEOUT_SECS`（默认仍 180，
    /// `timeouts::ANALYSIS` 常量不动）——让"180s 可覆盖"名副其实。
    pub fn with_analysis_timeout(&self) -> Self {
        self.clone_with_timeout(Duration::from_secs(analysis_http_timeout_secs()))
    }

    /// 创建新的 AiClient 实例并指定超时 / Clone with a different timeout.
    ///
    /// reqwest Client 的超时在构建时固定，此方法重建 HTTP 客户端。
    /// The reqwest Client timeout is baked in at construction, so this rebuilds the client.
    ///
    /// # 使用分级超时 / Using graded timeouts
    /// ```ignore
    /// let chat_client = client.clone_with_timeout(timeouts::CHAT);
    /// let analysis_client = client.clone_with_timeout(timeouts::ANALYSIS);
    /// ```
    pub fn clone_with_timeout(&self, timeout: Duration) -> Self {
        let mut new = self.clone();
        new.timeout = timeout;
        new.local_client = build_http_client_with_proxy(true, timeout, true);
        new.cloud_client = build_http_client_with_proxy(false, timeout, true);
        new
    }

    /// Switch to Gemini CLI subprocess mode.
    pub fn set_gemini_cli(&mut self, path: &str) {
        self.provider_mode = AiProviderMode::GeminiCli;
        self.gemini_cli_path = Some(path.to_string());
    }

    /// Check if this client is in Gemini CLI subprocess mode.
    pub fn is_gemini_cli_mode(&self) -> bool {
        self.provider_mode == AiProviderMode::GeminiCli
    }

    /// 获取最近一次 AI 调用的用量信息，读取后清空。
    /// Returns last call's usage info and clears it.
    pub fn take_last_usage(&self) -> Option<AiUsageInfo> {
        self.last_usage.write().map_or(None, |mut w| w.take())
    }

    /// 测试专用：预置 last_usage 槽，用于验证 `take_last_usage` /
    /// `Database::log_ai_call` 的读后即清与落账语义，不经网络调用。
    #[cfg(test)]
    pub(crate) fn set_last_usage_for_tests(&self, input: i64, output: i64) {
        if let Ok(mut w) = self.last_usage.write() {
            *w = Some(AiUsageInfo {
                input_tokens: input,
                output_tokens: output,
            });
        }
    }

    /// 当前主服务商名称 / Primary provider name.
    pub fn provider_name(&self) -> &str {
        &self.primary.name
    }

    /// Add a fallback AI provider.
    pub fn add_fallback(&mut self, base_url: &str, api_key: &str, model: &str, name: &str) {
        self.fallbacks.push(AiProvider {
            name: name.to_string(),
            base_url: base_url.to_string(),
            api_key: api_key.to_string(),
            model: normalize_model_for_provider(base_url, model),
        });
    }

    /// Try a single provider with retries.
    pub(super) async fn try_provider(
        &self,
        provider: &AiProvider,
        messages: &[Message],
        temperature: f32,
    ) -> Result<String> {
        let is_anthropic = provider.base_url.contains("anthropic");

        if is_anthropic {
            return self
                .try_provider_anthropic(provider, messages, temperature)
                .await;
        }

        let request_body = serde_json::to_value(ChatRequest {
            max_tokens: Some(16384),
            model: provider.model.clone(),
            messages: messages.to_vec(),
            temperature,
        })?;

        self.send_openai_request(provider, &request_body, messages.len())
            .await
    }

    /// 判断 HTTP 429 响应是否属于配额耗尽/欠费类硬错（重试退避无意义，应立即切换备用通道）。
    pub(super) fn is_quota_exhausted_429(raw_text: &str) -> bool {
        let lower = raw_text.to_ascii_lowercase();
        lower.contains("exceeded your current quota")
            || lower.contains("insufficient_quota")
            || lower.contains("quota exceeded")
            || lower.contains("billing")
            || lower.contains("credit balance")
            || (lower.contains("quota") && lower.contains("resource_exhausted"))
    }

    pub(super) fn quota_cooldown_key(provider: &AiProvider) -> String {
        format!(
            "{}::{}",
            provider.base_url.trim_end_matches('/'),
            provider.model
        )
    }

    pub(super) fn mark_quota_cooldown(provider: &AiProvider) {
        let key = Self::quota_cooldown_key(provider);
        if let Ok(mut map) = quota_cooldown_store().write() {
            map.insert(
                key,
                Instant::now() + Duration::from_secs(QUOTA_COOLDOWN_SECS),
            );
        }
    }

    pub(super) fn is_in_quota_cooldown(provider: &AiProvider) -> bool {
        let key = Self::quota_cooldown_key(provider);
        let Ok(map) = quota_cooldown_store().read() else {
            return false;
        };
        map.get(&key).is_some_and(|until| Instant::now() < *until)
    }

    #[cfg(test)]
    pub(super) fn clear_quota_cooldown(provider: &AiProvider) {
        let key = Self::quota_cooldown_key(provider);
        if let Ok(mut map) = quota_cooldown_store().write() {
            map.remove(&key);
        }
    }

    /// 判断模型/端点是否支持多模态看图。
    pub(super) fn supports_vision(provider: &AiProvider) -> bool {
        let base = provider.base_url.to_ascii_lowercase();
        let model = provider.model.to_ascii_lowercase();
        if model.contains("deepseek") || model.contains("kimi") || model == "glm-5.3" {
            return false;
        }
        base.contains("sensenova")
            || base.contains("xiaomimimo")
            || base.contains("googleapis")
            || base.contains("openai.com")
            || base.contains("openrouter")
            || base.contains("dashscope")
            || base.contains("anthropic")
            || model.contains("vl")
            || model.contains("vision")
            || model.contains("omni")
            || model.contains("gemini")
            || model.contains("gpt-4o")
            || model.contains("gpt-5")
            || model.contains("sensenova")
            || model.contains("mimo")
    }

    /// 使用 OpenAI Vision 兼容格式向单个服务商发送多模态图文请求。
    pub(super) async fn try_provider_vision(
        &self,
        provider: &AiProvider,
        system: &str,
        prompt: &str,
        image_base64_urls: &[String],
        temperature: f32,
    ) -> Result<String> {
        if !Self::supports_vision(provider) {
            return Err(anyhow::anyhow!(
                "当前服务商/模型（{} / {}）不支持多模态看图，请在设置中配置商汤 SenseNova、小米 MiMo 或 Gemini 等视觉模型。",
                provider.name,
                provider.model
            ));
        }

        let mut user_content: Vec<Value> = vec![serde_json::json!({
            "type": "text",
            "text": prompt,
        })];
        for url in image_base64_urls {
            let trimmed = url.trim();
            if trimmed.is_empty() {
                continue;
            }
            let data_url = if trimmed.starts_with("data:image/") || trimmed.starts_with("http") {
                trimmed.to_string()
            } else {
                format!("data:image/png;base64,{trimmed}")
            };
            user_content.push(serde_json::json!({
                "type": "image_url",
                "image_url": { "url": data_url }
            }));
        }

        let mut msgs = Vec::new();
        if !system.trim().is_empty() {
            msgs.push(serde_json::json!({ "role": "system", "content": system }));
        }
        msgs.push(serde_json::json!({ "role": "user", "content": user_content }));

        let request_body = serde_json::json!({
            "max_tokens": 8192,
            "model": provider.model,
            "messages": msgs,
            "temperature": temperature,
        });

        self.send_openai_request(provider, &request_body, 2).await
    }

    /// 共用的 OpenAI 兼容 JSON 请求发送、429 退避重试与用量记录逻辑。
    async fn send_openai_request(
        &self,
        provider: &AiProvider,
        request_body: &Value,
        msg_count: usize,
    ) -> Result<String> {
        let max_retries = PROVIDER_MAX_RETRIES;
        let mut last_err = None;
        for attempt in 0..max_retries {
            if attempt > 0 {
                let delay = Duration::from_secs(2);
                tokio::time::sleep(delay).await;
            }

            let req_url = format!(
                "{}/chat/completions",
                provider.base_url.trim_end_matches('/')
            );
            tracing::debug!(
                "[{}] POST {} model={} messages={}",
                provider.name,
                req_url,
                provider.model,
                msg_count
            );
            match self
                .http_client_for(&provider.base_url)
                .post(&req_url)
                .header("Authorization", format!("Bearer {}", provider.api_key))
                .json(request_body)
                .send()
                .await
            {
                Ok(resp) => {
                    let status = resp.status();

                    if status.as_u16() == 429 {
                        let retry_after = resp
                            .headers()
                            .get("retry-after")
                            .and_then(|v| v.to_str().ok())
                            .and_then(|v| v.parse::<u64>().ok());
                        let raw_text = resp.text().await.unwrap_or_default();
                        tracing::warn!(
                            "[{}] rate limited (429): {}",
                            provider.name,
                            safe_truncate(&raw_text, 100)
                        );
                        if Self::is_quota_exhausted_429(&raw_text) {
                            Self::mark_quota_cooldown(provider);
                            tracing::warn!(
                                "[{}] quota exhausted (429), entering {}s cooldown and failing fast to fallback provider",
                                provider.name,
                                QUOTA_COOLDOWN_SECS
                            );
                            return Err(anyhow::anyhow!(
                                "AI 配额已超限（HTTP 429），已立即切换备用通道"
                            ));
                        }
                        if attempt < max_retries - 1 {
                            let delay = retry_after.map(Duration::from_secs).unwrap_or_else(|| {
                                Duration::from_secs(2u64.pow(attempt as u32 + 1))
                            });
                            tracing::info!(
                                "[{}] retrying after {}s due to rate limit...",
                                provider.name,
                                delay.as_secs()
                            );
                            tokio::time::sleep(delay).await;
                            last_err = Some(anyhow::anyhow!("AI 频率限制，请稍后再试"));
                            continue;
                        }
                        return Err(anyhow::anyhow!("AI 频率限制，请稍后再试"));
                    }

                    if status.as_u16() == 401 || status.as_u16() == 403 {
                        let raw_text = resp.text().await.unwrap_or_default();
                        tracing::warn!(
                            "[{}] auth error ({}): {}",
                            provider.name,
                            status.as_u16(),
                            safe_truncate(&raw_text, 200)
                        );
                        return Err(anyhow::anyhow!(
                            "AI API Key 无效或已过期。请到「设置」页面检查 API Key 配置。"
                        ));
                    }

                    let raw_text = match resp.text().await {
                        Ok(text) => text,
                        Err(e) => {
                            if attempt < max_retries - 1 {
                                last_err = Some(anyhow::anyhow!("AI 响应读取中断: {}", e));
                                continue;
                            }
                            return Err(anyhow::anyhow!(
                                "AI 响应读取失败（连接中断）。可能原因：\n\
                                 1. API Key 无效或余额不足\n\
                                 2. 网络不稳定\n\
                                 3. AI 服务暂时不可用\n\
                                 请到「设置」检查 AI 配置。"
                            ));
                        }
                    };
                    tracing::debug!(
                        "[{}] status={} body_len={} body_preview={}",
                        provider.name,
                        status.as_u16(),
                        raw_text.len(),
                        safe_truncate(&raw_text, 120)
                    );
                    let content = extract_chat_content(&raw_text);
                    // 解析并存储用量信息，供成本追踪使用
                    if let Some(usage) = extract_usage(&raw_text) {
                        let _ = self.last_usage.write().map(|mut w| {
                            *w = Some(usage);
                        });
                    }

                    if !status.is_success() && (status.as_u16() == 400 || status.as_u16() == 404) {
                        // 400/404（例如 model is not found）无法通过原地重试同一个模型修复，
                        // 立即返回 Err 让 send_chat_inner 自动降级切换到 fallback 模型链。
                        let err_msg = if content.starts_with("AI 错误") {
                            content
                        } else {
                            format!(
                                "AI 错误：HTTP {} ({})",
                                status.as_u16(),
                                safe_truncate(&raw_text, 200)
                            )
                        };
                        return Err(anyhow::anyhow!("{}", err_msg));
                    }

                    if crate::error::error_kind(status.as_u16()).should_retry()
                        && attempt < max_retries - 1
                    {
                        last_err = Some(anyhow::anyhow!("Server error {}", status));
                        continue;
                    }

                    if content.starts_with("AI 错误") {
                        if attempt < max_retries - 1 {
                            last_err = Some(anyhow::anyhow!("{}", content));
                            continue;
                        }
                        return Err(anyhow::anyhow!("{}", content));
                    }

                    if !status.is_success() {
                        return Err(anyhow::anyhow!(
                            "AI 错误：HTTP {} ({})",
                            status.as_u16(),
                            safe_truncate(&raw_text, 200)
                        ));
                    }

                    return Ok(content);
                }
                Err(e) => {
                    if e.is_connect() && provider.base_url.contains("localhost") {
                        return Err(anyhow::anyhow!(
                            "AI 未配置。请打开「设置」页面，配置云端 AI 服务（如智谱 GLM、OpenRouter 等）。\
                             当前默认连接本地 Ollama (localhost:11434)，手机端不可用。"
                        ));
                    }
                    if attempt < max_retries - 1 && (e.is_timeout() || e.is_connect()) {
                        last_err = Some(e.into());
                        continue;
                    }
                    return Err(e.into());
                }
            }
        }

        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Provider {} failed", provider.name)))
    }

    /// Anthropic Messages API: different auth, endpoint, and request/response format.
    async fn try_provider_anthropic(
        &self,
        provider: &AiProvider,
        messages: &[Message],
        temperature: f32,
    ) -> Result<String> {
        // Separate system message from conversation messages
        let mut system_prompt = String::new();
        let mut chat_messages: Vec<serde_json::Value> = Vec::new();

        for msg in messages {
            if msg.role == "system" {
                if !system_prompt.is_empty() {
                    system_prompt.push('\n');
                }
                system_prompt.push_str(&msg.content);
            } else {
                chat_messages.push(serde_json::json!({
                    "role": msg.role,
                    "content": msg.content
                }));
            }
        }

        let mut body = serde_json::json!({
            "model": provider.model,
            "max_tokens": 8192,
            "messages": chat_messages,
            "temperature": temperature,
        });
        if !system_prompt.is_empty() {
            body["system"] = serde_json::json!(system_prompt);
        }

        let req_url = format!("{}/messages", provider.base_url.trim_end_matches('/'));

        let max_retries = PROVIDER_MAX_RETRIES;
        let mut last_err = None;
        for attempt in 0..max_retries {
            if attempt > 0 {
                tokio::time::sleep(Duration::from_secs(2)).await;
            }

            match self
                .http_client_for(&provider.base_url)
                .post(&req_url)
                .header("x-api-key", &provider.api_key)
                .header("anthropic-version", "2023-06-01")
                .json(&body)
                .send()
                .await
            {
                Ok(resp) => {
                    let status = resp.status();
                    if status.as_u16() == 429 {
                        let raw = resp.text().await.unwrap_or_default();
                        tracing::warn!("[{}] rate limited (429)", provider.name);
                        if attempt < max_retries - 1 {
                            tokio::time::sleep(Duration::from_secs(2u64.pow(attempt as u32 + 1)))
                                .await;
                            last_err = Some(anyhow::anyhow!("Anthropic 频率限制"));
                            continue;
                        }
                        return Err(anyhow::anyhow!(
                            "Anthropic 频率限制: {}",
                            safe_truncate(&raw, 200)
                        ));
                    }
                    if status.as_u16() == 401 || status.as_u16() == 403 {
                        let raw = resp.text().await.unwrap_or_default();
                        return Err(anyhow::anyhow!(
                            "Anthropic API Key 无效: {}",
                            safe_truncate(&raw, 200)
                        ));
                    }
                    if !status.is_success() {
                        let raw = resp.text().await.unwrap_or_default();
                        if crate::error::error_kind(status.as_u16()).should_retry()
                            && attempt < max_retries - 1
                        {
                            tracing::warn!(
                                "[{}] Anthropic retryable error ({}): {}",
                                provider.name,
                                status.as_u16(),
                                safe_truncate(&raw, 200)
                            );
                            last_err = Some(anyhow::anyhow!(
                                "Anthropic HTTP {}: {}",
                                status.as_u16(),
                                safe_truncate(&raw, 200)
                            ));
                            continue;
                        }
                        return Err(anyhow::anyhow!(
                            "Anthropic HTTP {}: {}",
                            status.as_u16(),
                            safe_truncate(&raw, 300)
                        ));
                    }

                    let raw_text = resp.text().await?;
                    // 记录 Anthropic Token 用量供成本追踪与预算熔断使用
                    if let Some(usage) = extract_usage(&raw_text) {
                        let _ = self.last_usage.write().map(|mut w| {
                            *w = Some(usage);
                        });
                    }
                    // Anthropic response: { "content": [{"type": "text", "text": "..."}] }
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw_text) {
                        if let Some(content_arr) = val["content"].as_array() {
                            let mut text = String::new();
                            for block in content_arr {
                                if block["type"].as_str() == Some("text") {
                                    if let Some(t) = block["text"].as_str() {
                                        text.push_str(t);
                                    }
                                }
                            }
                            if !text.is_empty() {
                                return Ok(text);
                            }
                        }
                        // Check for error
                        if let Some(err) = val["error"]["message"].as_str() {
                            return Err(anyhow::anyhow!("Anthropic: {}", err));
                        }
                    }
                    return Err(anyhow::anyhow!(
                        "Anthropic 响应解析失败: {}",
                        safe_truncate(&raw_text, 300)
                    ));
                }
                Err(e) => {
                    last_err = Some(anyhow::anyhow!("Anthropic 请求失败: {}", e));
                    if attempt < max_retries - 1 {
                        continue;
                    }
                }
            }
        }

        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Anthropic provider failed")))
    }

    /// 单次 AI 调用的全局超时上限。
    /// 单次 AI 调用的全局超时上限。可通过环境变量 INNOFORGE_AI_GLOBAL_TIMEOUT_SECS 覆盖。
    pub(crate) fn global_timeout_secs() -> u64 {
        std::env::var("INNOFORGE_AI_GLOBAL_TIMEOUT_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(300)
    }

    /// Get the current model name.
    pub fn model_name(&self) -> &str {
        &self.primary.model
    }

    /// Send a simple chat request for RAG (public API for external modules).
    pub async fn send_rag_chat(&self, prompt: &str, temperature: f32) -> Result<String> {
        let messages: Vec<Message> = vec![Message {
            role: "system".to_string(),
            content: prompt.to_string(),
        }];
        self.send_chat(messages, temperature).await
    }

    /// Send a raw JSON body to the AI provider.
    pub async fn send_json_body(&self, body: serde_json::Value) -> Result<String> {
        match tokio::time::timeout(
            Duration::from_secs(Self::global_timeout_secs()),
            self.send_json_body_inner(body),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => Err(anyhow::anyhow!(
                "AI 调用超时（全局上限 {}s）。请检查网络或更换 AI 服务商。",
                Self::global_timeout_secs()
            )),
        }
    }

    /// 检查原始 JSON 请求体是否包含多模态图片分片（`type == "image_url"`）
    pub(super) fn body_has_image_parts(body: &serde_json::Value) -> bool {
        body.get("messages")
            .and_then(|m| m.as_array())
            .is_some_and(|msgs| {
                msgs.iter().any(|msg| {
                    msg.get("content")
                        .and_then(|c| c.as_array())
                        .is_some_and(|parts| {
                            parts.iter().any(|p| {
                                p.get("type").and_then(|t| t.as_str()) == Some("image_url")
                            })
                        })
                })
            })
    }

    /// 构造发送给指定 provider 的 JSON 请求体：强制将 `model` 覆写为当前 provider 规范化模型名，
    /// 彻底杜绝多模态故障转移时把主模型名透传给备用通道导致连环 429/404 的缺陷。
    pub(super) fn prepare_provider_json_body(
        provider: &AiProvider,
        body: &serde_json::Value,
    ) -> serde_json::Value {
        let mut req_body = body.clone();
        if let Some(obj) = req_body.as_object_mut() {
            let normalized_model =
                normalize_model_for_provider(&provider.base_url, &provider.model);
            if !normalized_model.is_empty() {
                obj.insert(
                    "model".to_string(),
                    serde_json::Value::String(normalized_model),
                );
            }
        }
        req_body
    }

    async fn send_json_body_inner(&self, body: serde_json::Value) -> Result<String> {
        let has_images = Self::body_has_image_parts(&body);
        let mut last_err = anyhow::anyhow!("All providers failed");
        let mut failed_chain: Vec<String> = Vec::new();
        let mut tried_vision_provider = false;

        // Try primary
        if has_images && !Self::supports_vision(&self.primary) {
            tracing::warn!(
                "[{}] skipped for image payload: model '{}' does not support vision",
                self.primary.name,
                self.primary.model
            );
            failed_chain.push(format!(
                "{}({}): 不支持多模态看图",
                self.primary.name, self.primary.model
            ));
        } else {
            tried_vision_provider = true;
            match self.try_provider_with_body(&self.primary, &body).await {
                Ok(content) => return Ok(content),
                Err(e) => {
                    failed_chain.push(format!(
                        "{}({}): {}",
                        self.primary.name, self.primary.model, e
                    ));
                    if self.fallbacks.is_empty() {
                        return Err(e);
                    }
                    tracing::warn!("[{}] failed: {}, trying fallbacks...", self.primary.name, e);
                    last_err = e;
                }
            }
        }

        for fallback in &self.fallbacks {
            if has_images && !Self::supports_vision(fallback) {
                tracing::info!(
                    "[failover] skipping non-vision fallback {} ({})",
                    fallback.name,
                    fallback.model
                );
                failed_chain.push(format!(
                    "{}({}): 不支持多模态看图（已跳过）",
                    fallback.name, fallback.model
                ));
                continue;
            }
            tried_vision_provider = true;
            tracing::info!(
                "[failover] trying {} (model={})...",
                fallback.name,
                fallback.model
            );
            match self.try_provider_with_body(fallback, &body).await {
                Ok(content) => {
                    tracing::info!("[failover] {} succeeded", fallback.name);
                    return Ok(content);
                }
                Err(e) => {
                    failed_chain.push(format!("{}({}): {}", fallback.name, fallback.model, e));
                    last_err = e;
                }
            }
        }

        if has_images && !tried_vision_provider {
            return Err(anyhow::anyhow!(
                "当前已配置的模型均不支持多模态看图（{}）。请前往「设置」切换支持视觉的模型（如 Gemini / GPT-4o / Qwen-VL / SenseNova）后再上传图片。",
                failed_chain.join(" | ")
            ));
        }
        if failed_chain.is_empty() {
            Err(last_err)
        } else {
            Err(anyhow::anyhow!(
                "AI 多通道均失败（{}）。如遇 HTTP 429 配额/频率超限，可稍候重试或在「设置」页更换服务商/Key。",
                failed_chain.join(" | ")
            ))
        }
    }

    /// 将 OpenAI 兼容 JSON body 转换为 Anthropic `/messages` 请求体（支持多模态图文）。
    fn convert_body_to_anthropic(
        provider: &AiProvider,
        body: &serde_json::Value,
    ) -> serde_json::Value {
        let mut system_parts = Vec::new();
        let mut out_messages = Vec::new();

        if let Some(msgs) = body.get("messages").and_then(|v| v.as_array()) {
            for msg in msgs {
                let role = msg.get("role").and_then(|v| v.as_str()).unwrap_or("user");
                if role == "system" {
                    if let Some(s) = msg.get("content").and_then(|v| v.as_str()) {
                        if !s.is_empty() {
                            system_parts.push(s.to_string());
                        }
                    }
                    continue;
                }
                let mapped_content = if let Some(s) = msg.get("content").and_then(|v| v.as_str()) {
                    serde_json::Value::String(s.to_string())
                } else if let Some(parts) = msg.get("content").and_then(|v| v.as_array()) {
                    let mut blocks = Vec::new();
                    for part in parts {
                        let ptype = part.get("type").and_then(|v| v.as_str()).unwrap_or("");
                        if ptype == "text" {
                            if let Some(t) = part.get("text").and_then(|v| v.as_str()) {
                                blocks.push(serde_json::json!({ "type": "text", "text": t }));
                            }
                        } else if ptype == "image_url" {
                            let url = part
                                .pointer("/image_url/url")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            if let Some(rest) = url.strip_prefix("data:") {
                                if let Some((meta, data)) = rest.split_once(";base64,") {
                                    blocks.push(serde_json::json!({
                                        "type": "image",
                                        "source": {
                                            "type": "base64",
                                            "media_type": meta,
                                            "data": data,
                                        }
                                    }));
                                    continue;
                                }
                            }
                            if !url.is_empty() {
                                blocks.push(serde_json::json!({
                                    "type": "image",
                                    "source": { "type": "url", "url": url }
                                }));
                            }
                        }
                    }
                    serde_json::Value::Array(blocks)
                } else {
                    serde_json::Value::String(String::new())
                };
                out_messages.push(serde_json::json!({
                    "role": if role == "assistant" { "assistant" } else { "user" },
                    "content": mapped_content,
                }));
            }
        }

        let max_tokens = body
            .get("max_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(8192);
        let mut out = serde_json::json!({
            "model": provider.model,
            "max_tokens": max_tokens,
            "messages": out_messages,
        });
        if let Some(temp) = body.get("temperature").and_then(|v| v.as_f64()) {
            out["temperature"] = serde_json::json!(temp);
        }
        if !system_parts.is_empty() {
            out["system"] = serde_json::json!(system_parts.join("\n"));
        }
        out
    }

    async fn try_provider_body_anthropic(
        &self,
        provider: &AiProvider,
        body: &serde_json::Value,
    ) -> Result<String> {
        let req_body = Self::convert_body_to_anthropic(provider, body);
        let req_url = format!("{}/messages", provider.base_url.trim_end_matches('/'));
        let max_retries = PROVIDER_MAX_RETRIES;
        let mut last_err = None;
        for attempt in 0..max_retries {
            if attempt > 0 {
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
            match self
                .http_client_for(&provider.base_url)
                .post(&req_url)
                .header("x-api-key", &provider.api_key)
                .header("anthropic-version", "2023-06-01")
                .json(&req_body)
                .send()
                .await
            {
                Ok(resp) => {
                    let status = resp.status();
                    if status.as_u16() == 429 {
                        let raw = resp.text().await.unwrap_or_default();
                        if attempt < max_retries - 1 {
                            tokio::time::sleep(Duration::from_secs(2u64.pow(attempt as u32 + 1)))
                                .await;
                            last_err = Some(anyhow::anyhow!("Anthropic 频率限制"));
                            continue;
                        }
                        return Err(anyhow::anyhow!(
                            "Anthropic 频率限制: {}",
                            safe_truncate(&raw, 200)
                        ));
                    }
                    if status.as_u16() == 401 || status.as_u16() == 403 {
                        let raw = resp.text().await.unwrap_or_default();
                        return Err(anyhow::anyhow!(
                            "Anthropic API Key 无效: {}",
                            safe_truncate(&raw, 200)
                        ));
                    }
                    let raw_text = resp.text().await?;
                    if !status.is_success() {
                        if crate::error::error_kind(status.as_u16()).should_retry()
                            && attempt < max_retries - 1
                        {
                            last_err = Some(anyhow::anyhow!(
                                "Anthropic HTTP {}: {}",
                                status.as_u16(),
                                safe_truncate(&raw_text, 200)
                            ));
                            continue;
                        }
                        return Err(anyhow::anyhow!(
                            "Anthropic HTTP {}: {}",
                            status.as_u16(),
                            safe_truncate(&raw_text, 300)
                        ));
                    }
                    if let Some(usage) = extract_usage(&raw_text) {
                        let _ = self.last_usage.write().map(|mut w| {
                            *w = Some(usage);
                        });
                    }
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw_text) {
                        if let Some(content_arr) = val["content"].as_array() {
                            let mut text = String::new();
                            for block in content_arr {
                                if block["type"].as_str() == Some("text") {
                                    if let Some(t) = block["text"].as_str() {
                                        text.push_str(t);
                                    }
                                }
                            }
                            if !text.is_empty() {
                                return Ok(text);
                            }
                        }
                        if let Some(err) = val["error"]["message"].as_str() {
                            return Err(anyhow::anyhow!("Anthropic: {}", err));
                        }
                    }
                    return Err(anyhow::anyhow!(
                        "Anthropic 响应解析失败: {}",
                        safe_truncate(&raw_text, 300)
                    ));
                }
                Err(e) => {
                    last_err = Some(anyhow::anyhow!("Anthropic 请求失败: {}", e));
                    if attempt < max_retries - 1 {
                        continue;
                    }
                }
            }
        }
        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Anthropic provider failed")))
    }

    /// Try a single provider with a raw JSON body (for multimodal etc.)
    async fn try_provider_with_body(
        &self,
        provider: &AiProvider,
        body: &serde_json::Value,
    ) -> Result<String> {
        if provider.base_url.to_ascii_lowercase().contains("anthropic") {
            return self.try_provider_body_anthropic(provider, body).await;
        }
        let req_body = Self::prepare_provider_json_body(provider, body);
        let max_retries = PROVIDER_MAX_RETRIES;
        let mut last_err = None;
        for attempt in 0..max_retries {
            if attempt > 0 {
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
            match self
                .http_client_for(&provider.base_url)
                .post(format!(
                    "{}/chat/completions",
                    provider.base_url.trim_end_matches('/')
                ))
                .header("Authorization", format!("Bearer {}", provider.api_key))
                .json(&req_body)
                .send()
                .await
            {
                Ok(resp) => {
                    let status = resp.status();
                    if status.as_u16() == 429 {
                        let retry_after = resp
                            .headers()
                            .get("retry-after")
                            .and_then(|v| v.to_str().ok())
                            .and_then(|v| v.parse::<u64>().ok());
                        let raw_text = resp.text().await.unwrap_or_default();
                        tracing::warn!(
                            "[{}] rate limited (429): {}",
                            provider.name,
                            safe_truncate(&raw_text, 100)
                        );
                        let is_quota = Self::is_quota_exhausted_429(&raw_text);
                        let err_msg = if is_quota {
                            "HTTP 429 配额已超限（非模型不支持图片）"
                        } else {
                            "HTTP 429 请求频率超限，请稍后再试"
                        };
                        if is_quota {
                            Self::mark_quota_cooldown(provider);
                            tracing::warn!(
                                "[{}] multimodal quota exhausted (429), entering {}s cooldown and failing fast to fallback provider",
                                provider.name,
                                QUOTA_COOLDOWN_SECS
                            );
                            return Err(anyhow::anyhow!("{err_msg}"));
                        }
                        if attempt < max_retries - 1 {
                            let delay = retry_after.map(Duration::from_secs).unwrap_or_else(|| {
                                Duration::from_secs(2u64.pow(attempt as u32 + 1))
                            });
                            tracing::info!(
                                "[{}] retrying after {}s due to rate limit...",
                                provider.name,
                                delay.as_secs()
                            );
                            tokio::time::sleep(delay).await;
                            last_err = Some(anyhow::anyhow!("{err_msg}"));
                            continue;
                        }
                        return Err(anyhow::anyhow!("{err_msg}"));
                    }
                    if status.as_u16() == 401 || status.as_u16() == 403 {
                        let raw_text = resp.text().await.unwrap_or_default();
                        tracing::warn!(
                            "[{}] auth error ({}): {}",
                            provider.name,
                            status.as_u16(),
                            safe_truncate(&raw_text, 200)
                        );
                        return Err(anyhow::anyhow!(
                            "AI API Key 无效或已过期。请到「设置」页面检查 API Key 配置。"
                        ));
                    }
                    let raw_text = match resp.text().await {
                        Ok(text) => text,
                        Err(e) => {
                            if attempt < max_retries - 1 {
                                last_err = Some(anyhow::anyhow!("AI 响应读取中断: {}", e));
                                continue;
                            }
                            return Err(anyhow::anyhow!("AI 响应读取失败（连接中断）。可能原因：\n 1. API Key 无效或余额不足\n 2. 网络不稳定\n 3. AI 服务暂时不可用\n 请到「设置」检查 AI 配置。"));
                        }
                    };
                    let content = extract_chat_content(&raw_text);
                    // 解析并存储用量信息，供成本追踪使用
                    if let Some(usage) = extract_usage(&raw_text) {
                        let _ = self.last_usage.write().map(|mut w| {
                            *w = Some(usage);
                        });
                    }
                    if !status.is_success() && (status.as_u16() == 400 || status.as_u16() == 404) {
                        return Err(anyhow::anyhow!(
                            "HTTP {} {}",
                            status.as_u16(),
                            safe_truncate(&raw_text, 200)
                        ));
                    }
                    if crate::error::error_kind(status.as_u16()).should_retry() {
                        if attempt < max_retries - 1 {
                            last_err = Some(anyhow::anyhow!("Server error {}", status));
                            continue;
                        }
                        return Err(anyhow::anyhow!(
                            "HTTP {} {}",
                            status.as_u16(),
                            safe_truncate(&raw_text, 200)
                        ));
                    }
                    if !status.is_success() {
                        return Err(anyhow::anyhow!(
                            "HTTP {} {}",
                            status.as_u16(),
                            safe_truncate(&raw_text, 200)
                        ));
                    }
                    if content.starts_with("AI 错误") || content.starts_with("AI 响应解析失败")
                    {
                        if attempt < max_retries - 1 {
                            last_err = Some(anyhow::anyhow!("{}", content));
                            continue;
                        }
                        return Err(anyhow::anyhow!("{}", content));
                    }
                    return Ok(content);
                }
                Err(e) => {
                    if e.is_connect() && provider.base_url.contains("localhost") {
                        return Err(anyhow::anyhow!(
                            "AI 未配置。请打开「设置」页面，配置云端 AI 服务（如智谱 GLM、OpenRouter 等）。\
                             当前默认连接本地 Ollama (localhost:11434)，手机端不可用。"
                        ));
                    }
                    if attempt < max_retries - 1 && (e.is_timeout() || e.is_connect()) {
                        last_err = Some(e.into());
                        continue;
                    }
                    return Err(e.into());
                }
            }
        }
        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Provider {} failed", provider.name)))
    }

    /// 带全局超时的 AI 调用入口
    pub(super) async fn send_chat(
        &self,
        messages: Vec<Message>,
        temperature: f32,
    ) -> Result<String> {
        match tokio::time::timeout(
            Duration::from_secs(Self::global_timeout_secs()),
            self.send_chat_inner(messages, temperature),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => Err(anyhow::anyhow!(
                "AI 调用超时（全局上限 {}s）。请检查网络或更换 AI 服务商。",
                Self::global_timeout_secs()
            )),
        }
    }

    /// 调用 Gemini CLI 子进程进行 AI 推理 / Call Gemini CLI subprocess for AI inference.
    async fn call_gemini_cli(messages: &[Message], gemini_path: Option<&str>) -> Result<String> {
        let gemini_path = gemini_path.unwrap_or("gemini.cmd");

        // Build the conversation text from messages
        let mut prompt = String::new();
        for msg in messages {
            let label = match msg.role.as_str() {
                "system" => "System",
                "user" => "User",
                "assistant" => "Assistant",
                _ => &msg.role,
            };
            prompt.push_str(&format!("{}: {}\n", label, msg.content));
        }

        tracing::info!(
            "Gemini CLI subprocess: path={} prompt_len={}",
            gemini_path,
            prompt.len()
        );

        // Spawn Gemini CLI subprocess
        // On Windows, .cmd batch files are just wrappers for node scripts.
        // We resolve the actual JS file and run `node` directly to avoid
        // cmd.exe argument forwarding issues.
        let (program, extra_args) = if gemini_path.ends_with(".cmd") {
            // gemini.cmd resolves to:
            //   %dp0%\node_modules\@google\gemini-cli\bundle\gemini.js
            let dir = std::path::Path::new(gemini_path)
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."));
            let js_path = dir
                .join("node_modules")
                .join("@google")
                .join("gemini-cli")
                .join("bundle")
                .join("gemini.js");
            (
                "node".to_string(),
                vec![js_path.to_string_lossy().to_string()],
            )
        } else {
            (gemini_path.to_string(), vec![])
        };
        let output = tokio::process::Command::new(&program)
            .env("GEMINI_CLI_TRUST_WORKSPACE", "true")
            .args(&extra_args)
            .args(["-p", &prompt, "--skip-trust", "--output-format", "json"])
            .output()
            .await
            .map_err(|e| {
                anyhow::anyhow!(
                    "Gemini CLI 启动失败（{}）。请确认已安装 Gemini CLI（npm install -g @google/gemini-cli）。",
                    e
                )
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stderr_trimmed: String = stderr.chars().take(500).collect();
            return Err(anyhow::anyhow!(
                "Gemini CLI 执行失败（exit code: {}）: {}",
                output.status.code().unwrap_or(-1),
                stderr_trimmed
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);

        // Find JSON object in stdout (may have warnings/logs before it)
        let json_start = stdout
            .find('{')
            .ok_or_else(|| anyhow::anyhow!("Gemini CLI 输出中没有找到 JSON 响应"))?;
        let json_str = &stdout[json_start..];

        // Find matching closing brace
        let mut depth = 0;
        let json_end = json_str
            .char_indices()
            .find(|&(_, c)| {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                depth == 0 && c == '}'
            })
            .map(|(i, _)| i + 1)
            .unwrap_or(json_str.len());
        let json_str = &json_str[..json_end];

        let json: serde_json::Value = serde_json::from_str(json_str).map_err(|e| {
            anyhow::anyhow!(
                "Gemini CLI 响应解析失败: {} (preview: {})",
                e,
                safe_truncate(json_str, 200)
            )
        })?;

        json["response"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| anyhow::anyhow!("Gemini CLI 响应中缺少 response 字段"))
    }

    /// 内部实现：Gemini CLI 模式或依次尝试 primary + fallbacks（主通道处于 429 配额冷却时直连健康备用通道，全部备用失败仍兜底回试主通道）
    async fn send_chat_inner(&self, messages: Vec<Message>, temperature: f32) -> Result<String> {
        if self.provider_mode == AiProviderMode::GeminiCli {
            return Self::call_gemini_cli(&messages, self.gemini_cli_path.as_deref()).await;
        }

        let mut failed_chain: Vec<String> = Vec::new();
        let skip_primary_first =
            !self.fallbacks.is_empty() && Self::is_in_quota_cooldown(&self.primary);
        if skip_primary_first {
            tracing::debug!(
                "[{}] in quota cooldown, routing directly to fallback chain",
                self.primary.name
            );
        } else {
            match self
                .try_provider(&self.primary, &messages, temperature)
                .await
            {
                Ok(content) => return Ok(content),
                Err(e) => {
                    failed_chain.push(format!("{}: {}", self.primary.name, e));
                    if self.fallbacks.is_empty() {
                        return Err(e);
                    }
                    tracing::warn!("[{}] failed: {}, trying fallbacks...", self.primary.name, e);
                }
            }
        }

        let mut last_err = anyhow::anyhow!("All providers failed");
        for fallback in &self.fallbacks {
            if Self::is_in_quota_cooldown(fallback) {
                tracing::debug!("[failover] skipping {} (in quota cooldown)", fallback.name);
                continue;
            }
            tracing::info!("[failover] trying {}...", fallback.name);
            match self.try_provider(fallback, &messages, temperature).await {
                Ok(content) => {
                    tracing::info!("[failover] {} succeeded", fallback.name);
                    return Ok(content);
                }
                Err(e) => {
                    tracing::warn!("[failover] {} failed: {}", fallback.name, e);
                    failed_chain.push(format!("{}: {}", fallback.name, e));
                    last_err = e;
                }
            }
        }

        // 若因冷却跳过主通道且备用全挂，仍最后兜底试一次主通道，避免假死
        if skip_primary_first {
            match self
                .try_provider(&self.primary, &messages, temperature)
                .await
            {
                Ok(content) => return Ok(content),
                Err(e) => {
                    failed_chain.push(format!("{}: {}", self.primary.name, e));
                    last_err = e;
                }
            }
        }

        if failed_chain.is_empty() {
            Err(last_err)
        } else {
            Err(anyhow::anyhow!(
                "AI 多通道均失败（{}）。请检查对应服务商 Key/额度/网络状态。",
                failed_chain.join(" | ")
            ))
        }
    }

    async fn send_chat_inner_with_model(
        &self,
        messages: Vec<Message>,
        temperature: f32,
        model_override: Option<&str>,
    ) -> Result<String> {
        if self.provider_mode == AiProviderMode::GeminiCli {
            return Self::call_gemini_cli(&messages, self.gemini_cli_path.as_deref()).await;
        }

        let mut failed_chain: Vec<String> = Vec::new();
        let primary = Self::apply_model_override(&self.primary, model_override);
        let skip_primary_first = !self.fallbacks.is_empty() && Self::is_in_quota_cooldown(&primary);
        if skip_primary_first {
            tracing::debug!(
                "[{}] in quota cooldown, routing directly to fallback chain",
                primary.name
            );
        } else {
            match self.try_provider(&primary, &messages, temperature).await {
                Ok(content) => return Ok(content),
                Err(e) => {
                    failed_chain.push(format!("{}: {}", primary.name, e));
                    if self.fallbacks.is_empty() {
                        return Err(e);
                    }
                    tracing::warn!("[{}] failed: {}, trying fallbacks...", primary.name, e);
                }
            }
        }

        let mut last_err = anyhow::anyhow!("All providers failed");
        for fallback in &self.fallbacks {
            let fb = if Self::same_provider_host(&self.primary.base_url, &fallback.base_url) {
                Self::apply_model_override(fallback, model_override)
            } else {
                fallback.clone()
            };
            if Self::is_in_quota_cooldown(&fb) {
                tracing::debug!("[failover] skipping {} (in quota cooldown)", fb.name);
                continue;
            }
            tracing::info!("[failover] trying {}...", fb.name);
            match self.try_provider(&fb, &messages, temperature).await {
                Ok(content) => {
                    tracing::info!("[failover] {} succeeded", fb.name);
                    return Ok(content);
                }
                Err(e) => {
                    tracing::warn!("[failover] {} failed: {}", fb.name, e);
                    failed_chain.push(format!("{}: {}", fb.name, e));
                    last_err = e;
                }
            }
        }

        if skip_primary_first {
            match self.try_provider(&primary, &messages, temperature).await {
                Ok(content) => return Ok(content),
                Err(e) => {
                    failed_chain.push(format!("{}: {}", primary.name, e));
                    last_err = e;
                }
            }
        }

        if failed_chain.is_empty() {
            Err(last_err)
        } else {
            Err(anyhow::anyhow!(
                "AI 多通道均失败（{}）。请检查对应服务商 Key/额度/网络状态。",
                failed_chain.join(" | ")
            ))
        }
    }

    pub(super) async fn send_chat_expert(
        &self,
        messages: Vec<Message>,
        temperature: f32,
    ) -> Result<String> {
        // 使用 AiClient 已配置的模型（由 ai_client_expert 或 ai_client 决定），
        // 不再通过 env var 覆盖，确保设置页的模型选择生效。
        match tokio::time::timeout(
            Duration::from_secs(Self::global_timeout_secs()),
            self.send_chat_inner_with_model(messages, temperature, None),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => Err(anyhow::anyhow!(
                "AI 调用超时（全局上限 {}s）。请检查网络或更换 AI 服务商。",
                Self::global_timeout_secs()
            )),
        }
    }

    /// 使用指定模型发送聊天请求（用于结构化输出任务，如 Stage A 特征提取）。
    /// model_override 为 None 时使用客户端配置的默认模型。
    pub(super) async fn send_chat_expert_with_model(
        &self,
        messages: Vec<Message>,
        temperature: f32,
        model_override: Option<&str>,
    ) -> Result<String> {
        match tokio::time::timeout(
            Duration::from_secs(Self::global_timeout_secs()),
            self.send_chat_inner_with_model(messages, temperature, model_override),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => Err(anyhow::anyhow!(
                "AI 调用超时（全局上限 {}s）。请检查网络或更换 AI 服务商。",
                Self::global_timeout_secs()
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{provider_http_timeout_secs, timeouts, AiClient};
    use std::time::Duration;

    #[test]
    fn m2a_timeout_defaults_and_env_override() {
        // M2-A.1：ANALYSIS 常量默认保持 180（命令书要求默认不变）
        assert_eq!(timeouts::ANALYSIS, Duration::from_secs(180));
        assert_eq!(super::analysis_http_timeout_secs(), 180);
        assert_eq!(super::stream_first_token_timeout_secs(), 300);
        // env 覆盖（本测试独占这两个变量名，无并行竞争）
        std::env::set_var("INNOFORGE_AI_ANALYSIS_TIMEOUT_SECS", "777");
        std::env::set_var("INNOFORGE_AI_FIRST_TOKEN_TIMEOUT_SECS", "888");
        assert_eq!(super::analysis_http_timeout_secs(), 777);
        assert_eq!(super::stream_first_token_timeout_secs(), 888);
        std::env::remove_var("INNOFORGE_AI_ANALYSIS_TIMEOUT_SECS");
        std::env::remove_var("INNOFORGE_AI_FIRST_TOKEN_TIMEOUT_SECS");
        assert_eq!(super::analysis_http_timeout_secs(), 180);
        assert_eq!(super::stream_first_token_timeout_secs(), 300);
    }

    #[test]
    fn truncate_for_ai_strict_contains_integrity_warning() {
        // 严格变体（面向用户材料）必须包含「材料不完整」提示
        let long = "测试".repeat(200);
        let result = super::truncate_for_ai(&long, 100);
        assert!(
            result.contains("材料不完整"),
            "strict variant must contain 材料不完整, got: {result}"
        );
    }

    #[test]
    fn truncate_for_ai_internal_does_not_contain_integrity_warning() {
        // 内部转述变体不得包含「材料不完整」
        let long = "测试".repeat(200);
        let result = super::truncate_for_ai_internal(&long, 100, "审查员立论");
        assert!(
            !result.contains("材料不完整"),
            "internal variant must NOT contain 材料不完整, got: {result}"
        );
        assert!(
            result.contains("系统内部转述"),
            "internal variant must contain 系统内部转述, got: {result}"
        );
        assert!(
            result.contains("审查员立论"),
            "internal variant must contain the label, got: {result}"
        );
    }

    #[test]
    fn truncate_for_ai_internal_no_truncation_returns_original() {
        // 不超限时原样返回
        let short = "短文本";
        let result = super::truncate_for_ai_internal(short, 100, "代理师反驳");
        assert_eq!(result, short);
    }

    #[test]
    fn truncate_for_ai_no_truncation_returns_original() {
        // 严格变体不超限时也原样返回
        let short = "短文本";
        let result = super::truncate_for_ai(short, 100);
        assert_eq!(result, short);
    }

    #[test]
    fn single_ai_call_timeouts_are_within_configured_bounds() {
        // CHAT 保持 60 秒交互上限
        assert!(
            timeouts::CHAT <= Duration::from_secs(60),
            "CHAT timeout must not exceed 60 seconds"
        );
        // ANALYSIS 允许 180 秒（OA 三步→一步合并后单次需要 70-90 秒）
        assert!(
            timeouts::ANALYSIS <= Duration::from_secs(180),
            "ANALYSIS timeout must not exceed 180 seconds"
        );
        // ENRICHMENT 允许 300 秒
        assert!(
            timeouts::ENRICHMENT <= Duration::from_secs(300),
            "ENRICHMENT timeout must not exceed 300 seconds"
        );

        assert_eq!(
            provider_http_timeout_secs(),
            300,
            "default provider HTTP timeout must be 300 seconds"
        );
        assert_eq!(
            AiClient::global_timeout_secs(),
            300,
            "global AI timeout must be 300 seconds"
        );
    }

    #[test]
    fn normalize_model_strips_models_prefix_only_for_googleapis() {
        assert_eq!(
            super::normalize_model_for_provider(
                "https://generativelanguage.googleapis.com/v1beta/openai",
                "models/gemini-3.8-flash"
            ),
            "gemini-3.8-flash"
        );
        assert_eq!(
            super::normalize_model_for_provider(
                "https://generativelanguage.googleapis.com/v1beta/openai",
                "gemini-2.5-flash"
            ),
            "gemini-2.5-flash"
        );
        assert_eq!(
            super::normalize_model_for_provider(
                "https://openrouter.ai/api/v1",
                "models/custom-model"
            ),
            "models/custom-model"
        );
    }

    #[test]
    fn send_json_body_rewrites_model_on_failover_and_detects_vision_payload() {
        let img_body = serde_json::json!({
            "model": "gemini-3.8-flash",
            "messages": [
                {"role": "system", "content": "sys"},
                {"role": "user", "content": [
                    {"type": "text", "text": "分析这张专利附图"},
                    {"type": "image_url", "image_url": {"url": "data:image/png;base64,AAAA"}}
                ]}
            ]
        });
        assert!(AiClient::body_has_image_parts(&img_body));

        let text_body = serde_json::json!({
            "model": "gemini-3.8-flash",
            "messages": [{"role": "user", "content": "hello"}]
        });
        assert!(!AiClient::body_has_image_parts(&text_body));

        let fallback = super::AiProvider {
            name: "gemini-flash-lite-latest".into(),
            base_url: "https://generativelanguage.googleapis.com/v1beta/openai".into(),
            api_key: "k".into(),
            model: "models/gemini-flash-lite-latest".into(),
        };
        let rewritten = AiClient::prepare_provider_json_body(&fallback, &img_body);
        assert_eq!(
            rewritten["model"].as_str(),
            Some("gemini-flash-lite-latest"),
            "多模态故障转移必须把 body.model 覆写为备用通道模型名，禁止继续请求已限额主模型"
        );
        assert!(AiClient::supports_vision(&fallback));

        let non_vision = super::AiProvider {
            name: "deepseek".into(),
            base_url: "https://api.deepseek.com/v1".into(),
            api_key: "k".into(),
            model: "deepseek-chat".into(),
        };
        assert!(!AiClient::supports_vision(&non_vision));
    }

    #[test]
    fn quota_exhausted_429_distinguishes_quota_from_transient_rpm() {
        assert!(AiClient::is_quota_exhausted_429(
            r#"[{"error":{"code":429,"message":"You exceeded your current quota, please check your plan"}}]"#
        ));
        assert!(AiClient::is_quota_exhausted_429(
            r#"{"error":{"type":"insufficient_quota","message":"quota exceeded"}}"#
        ));
        assert!(AiClient::is_quota_exhausted_429(
            "Your credit balance is too low to access the API"
        ));
        assert!(!AiClient::is_quota_exhausted_429(
            r#"{"error":{"code":429,"message":"Rate limit reached: too many requests per minute"}}"#
        ));
    }

    #[test]
    fn quota_cooldown_marks_and_clears_provider() {
        let p = super::AiProvider {
            name: "primary".into(),
            base_url: "https://example.invalid/v1/".into(),
            api_key: "k".into(),
            model: "test-cooldown-model".into(),
        };
        AiClient::clear_quota_cooldown(&p);
        assert!(!AiClient::is_in_quota_cooldown(&p));
        AiClient::mark_quota_cooldown(&p);
        assert!(AiClient::is_in_quota_cooldown(&p));
        AiClient::clear_quota_cooldown(&p);
        assert!(!AiClient::is_in_quota_cooldown(&p));
    }

    async fn spawn_mock_http_server(
        responses: Vec<(u16, String)>,
    ) -> (
        std::net::SocketAddr,
        tokio::sync::mpsc::UnboundedReceiver<String>,
    ) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock server");
        let addr = listener.local_addr().expect("mock addr");
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        tokio::spawn(async move {
            for (status, body) in responses {
                if let Ok((mut sock, _)) = listener.accept().await {
                    let mut buf = vec![0u8; 8192];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(buf.get(..n).unwrap_or(&buf)).into_owned();
                    let _ = tx.send(req);
                    let resp = format!(
                        "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                    let _ = sock.shutdown().await;
                }
            }
        });
        (addr, rx)
    }

    #[tokio::test]
    async fn anthropic_provider_records_last_usage() {
        let body = serde_json::json!({
            "content": [{"type": "text", "text": "anthropic ok"}],
            "usage": {"input_tokens": 123, "output_tokens": 45}
        })
        .to_string();
        let (addr, _rx) = spawn_mock_http_server(vec![(200, body)]).await;
        let provider = super::AiProvider {
            name: "anthropic".into(),
            base_url: format!("http://127.0.0.1:{}/anthropic/v1", addr.port()),
            api_key: "sk-ant-test".into(),
            model: "claude-sonnet-4".into(),
        };
        let client = AiClient::with_config(&provider.base_url, &provider.api_key, &provider.model);
        let msgs = vec![super::Message {
            role: "user".into(),
            content: "hi".into(),
        }];
        let out = client
            .try_provider_anthropic(&provider, &msgs, 0.2)
            .await
            .expect("anthropic response");
        assert_eq!(out, "anthropic ok");
        let usage = client.take_last_usage().expect("usage should be recorded");
        assert_eq!(usage.input_tokens, 123);
        assert_eq!(usage.output_tokens, 45);
    }

    #[tokio::test]
    async fn try_provider_with_body_fails_on_400_and_triggers_fallback() {
        let (bad_addr, _rx1) =
            spawn_mock_http_server(vec![(400, "non-json bad request".into())]).await;
        let ok_body = serde_json::json!({
            "choices": [{"message": {"content": "fallback ok"}}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5}
        })
        .to_string();
        let (ok_addr, _rx2) = spawn_mock_http_server(vec![(200, ok_body)]).await;

        let mut client = AiClient::with_config(
            &format!("http://127.0.0.1:{}/v1", bad_addr.port()),
            "k1",
            "primary-model",
        );
        client.add_fallback(
            &format!("http://127.0.0.1:{}/v1", ok_addr.port()),
            "k2",
            "fallback-model",
            "backup",
        );

        let body = serde_json::json!({
            "model": "primary-model",
            "messages": [{"role": "user", "content": "hello"}]
        });
        let out = client
            .send_json_body_inner(body)
            .await
            .expect("400 on primary must fail over to fallback");
        assert_eq!(out, "fallback ok");
    }

    #[tokio::test]
    async fn send_chat_inner_with_model_does_not_leak_override_to_other_host() {
        let (bad_addr, _rx1) =
            spawn_mock_http_server(vec![(404, r#"{"error":{"message":"not found"}}"#.into())])
                .await;
        let ok_body = serde_json::json!({
            "choices": [{"message": {"content": "cross host ok"}}]
        })
        .to_string();
        let (ok_addr, mut ok_rx) = spawn_mock_http_server(vec![(200, ok_body)]).await;

        let mut client = AiClient::with_config(
            &format!("http://127.0.0.1:{}/v1", bad_addr.port()),
            "k1",
            "deepseek-chat",
        );
        // Use `localhost` (different host string from `127.0.0.1`) to model cross-provider fallback.
        client.add_fallback(
            &format!("http://localhost:{}/v1", ok_addr.port()),
            "k2",
            "fallback-own-model",
            "other-provider",
        );
        let msgs = vec![super::Message {
            role: "user".into(),
            content: "test".into(),
        }];
        let out = client
            .send_chat_inner_with_model(msgs, 0.2, Some("deepseek-reasoner"))
            .await
            .expect("fallback should succeed");
        assert_eq!(out, "cross host ok");
        let captured = ok_rx.recv().await.expect("captured request");
        assert!(
            captured.contains("fallback-own-model"),
            "fallback must keep its own model, got req: {captured}"
        );
        assert!(
            !captured.contains("deepseek-reasoner"),
            "primary model_override leaked to fallback: {captured}"
        );
    }

    #[test]
    fn provider_host_and_proxy_isolation_helpers_work() {
        assert!(AiClient::same_provider_host(
            "https://api.deepseek.com/v1",
            "https://api.deepseek.com/beta"
        ));
        assert!(!AiClient::same_provider_host(
            "https://api.deepseek.com/v1",
            "https://api.openai.com/v1"
        ));
        assert!(super::is_local_ai_host("http://127.0.0.1:11434/v1"));
        assert!(!super::is_local_ai_host("https://openrouter.ai/api/v1"));
    }
}
