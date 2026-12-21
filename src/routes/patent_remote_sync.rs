//! 跨网盘通用远端只读专利源增量同步模块（路线 B：协议无关，零厂商绑定）
//!
//! 原生支持两套开放标准协议，覆盖主流国内外网盘与对象存储（接收方免注册网盘账号、免装客户端）：
//! 1. **通用 WebDAV（`webdav`）**：兼容天翼云盘/阿里云盘/夸克/115 + OpenList (AList) 只读 WebDAV、
//!    坚果云、群晖 Synology NAS、Nextcloud、OwnCloud 与 Rclone WebDAV。
//!    支持安全跟随 `302 重定向`（如 OpenList -> 天翼云 CDN 直链），且跨域名跳转绝不泄露 Basic/Bearer 凭证。
//! 2. **通用 HTTP(S) 清单订阅源（`manifest`）**：兼容 Cloudflare R2（自定义域名 / Worker）、
//!    阿里云 OSS、腾讯云 COS、七牛云、MinIO 与任意静态 HTTP 服务；拉取 `innoforge-feed.json`（或 `manifest.json`）
//!    对比增量，仅流式拉取新增/变更的 `.jsonl.gz` / `.jsonl` / `.csv` 并通过独立 SQLite WAL 写入。

use crate::routes::patent_import::{
    classify_sync_filename, free_disk_mb_for_db, free_disk_mb_for_path, is_temp_download_filename,
    normalize_auto_interval_mins, parse_any_patent_bytes, should_skip_sync_dir,
    sync_stream_csv_file, sync_stream_jsonl_file, table_dedup_stem_and_rank,
    table_ext_for_filename, validate_ipc_prefix_filter, PatentTableImportOptions, SyncFileKind,
    MIN_FREE_DISK_MB,
};
use crate::routes::AppState;
use axum::extract::State;
use axum::response::Json;
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;

const SETTING_REMOTE_MODE: &str = "patent_remote_sync_mode";
const SETTING_REMOTE_URL: &str = "patent_remote_sync_url";
const SETTING_REMOTE_USERNAME: &str = "patent_remote_sync_username";
const SETTING_REMOTE_PASSWORD: &str = "patent_remote_sync_password";
const SETTING_REMOTE_TOKEN: &str = "patent_remote_sync_token";
const SETTING_REMOTE_IPC_PREFIX: &str = "patent_remote_sync_ipc_prefix";
const SETTING_REMOTE_LIGHTWEIGHT: &str = "patent_remote_sync_lightweight";
const SETTING_REMOTE_AUTO_MINS: &str = "patent_remote_sync_auto_interval_mins";
const SETTING_REMOTE_LAST_AT: &str = "patent_remote_sync_last_at";
const SETTING_REMOTE_LAST_SUMMARY: &str = "patent_remote_sync_last_summary";
const SETTING_REMOTE_MANIFEST: &str = "patent_remote_sync_file_manifest";
const SETTING_REMOTE_ALLOW_PRIVATE_LAN: &str = "patent_remote_sync_allow_private_lan";

const MAX_REMOTE_DEPTH: usize = 4;
const MAX_REMOTE_FILES: usize = 4000;
const MAX_REMOTE_RAW_FILES: usize = MAX_REMOTE_FILES * 4; // 同词干先收齐多变体再去重，避免 >500 成对文件被提前截断
const MAX_REMOTE_FILE_BYTES: u64 = 200 * 1024 * 1024; // 单文件 200 MB 安全上限
const MAX_REDIRECT_HOPS: usize = 5;
const MAX_MANIFEST_BYTES: usize = 8 * 1024 * 1024;
const MAX_WEBDAV_XML_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteSyncRequest {
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub clear_password: bool,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub clear_token: bool,
    #[serde(default)]
    pub ipc_prefix: String,
    #[serde(default = "default_true")]
    pub lightweight: bool,
    #[serde(default)]
    pub auto_interval_mins: Option<u64>,
    /// 显式允许访问本机/局域网私网地址（本机 OpenList http://127.0.0.1:5244、局域网 NAS）。
    /// 默认 false；无论是否开启，云元数据地址（169.254.0.0/16、fe80::/10、fd00:ec2::254、
    /// metadata.google.internal 等）永远硬禁止。`None` 表示沿用已保存配置。
    #[serde(default)]
    pub allow_private_lan: Option<bool>,
    #[serde(default)]
    pub action: String, // "save" | "test" | "sync"
    #[serde(default)]
    pub force: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteSyncJobSnapshot {
    pub state: String,
    pub mode: String,
    pub url: String,
    pub current_file: String,
    pub files_done: usize,
    pub files_total: usize,
    pub deduped_pair_files: usize,
    pub imported_files: usize,
    pub skipped_unchanged_files: usize,
    pub imported_patents: usize,
    pub filtered_out: usize,
    pub chunks: usize,
    pub bytes_downloaded: u64,
    pub rows_per_sec: usize,
    pub free_disk_mb: Option<u64>,
    pub elapsed_secs: u64,
    pub sample_numbers: Vec<String>,
    pub summary: String,
    pub errors: Vec<String>,
}

impl Default for RemoteSyncJobSnapshot {
    fn default() -> Self {
        Self {
            state: "idle".to_string(),
            mode: "webdav".to_string(),
            url: String::new(),
            current_file: String::new(),
            files_done: 0,
            files_total: 0,
            deduped_pair_files: 0,
            imported_files: 0,
            skipped_unchanged_files: 0,
            imported_patents: 0,
            filtered_out: 0,
            chunks: 0,
            bytes_downloaded: 0,
            rows_per_sec: 0,
            free_disk_mb: None,
            elapsed_secs: 0,
            sample_numbers: Vec::new(),
            summary: String::new(),
            errors: Vec::new(),
        }
    }
}

struct RemoteSyncJobManager {
    snapshot: RemoteSyncJobSnapshot,
    cancel_flag: Arc<AtomicBool>,
}

impl Default for RemoteSyncJobManager {
    fn default() -> Self {
        Self {
            snapshot: RemoteSyncJobSnapshot::default(),
            cancel_flag: Arc::new(AtomicBool::new(false)),
        }
    }
}

static REMOTE_SYNC_MANAGER: OnceLock<Mutex<RemoteSyncJobManager>> = OnceLock::new();

fn remote_sync_manager() -> &'static Mutex<RemoteSyncJobManager> {
    REMOTE_SYNC_MANAGER.get_or_init(|| Mutex::new(RemoteSyncJobManager::default()))
}

fn current_remote_sync_snapshot() -> RemoteSyncJobSnapshot {
    remote_sync_manager()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .snapshot
        .clone()
}

fn update_remote_sync_snapshot(mutator: impl FnOnce(&mut RemoteSyncJobSnapshot)) {
    let mut guard = remote_sync_manager()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    mutator(&mut guard.snapshot);
}

#[derive(Debug, Clone)]
struct RemoteAuth {
    username: String,
    password: String,
    token: String,
}

#[derive(Debug, Clone)]
struct RemoteFileEntry {
    rel_path: String,
    download_url: String,
    sig: String,
    size: Option<u64>,
    kind: SyncFileKind,
    /// manifest 声明的 sha256（非空时下载后必须校验，截断/中间人篡改直接判失败）
    sha256: Option<String>,
}

fn normalize_remote_mode(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "manifest" | "http" | "https" | "r2" | "oss" | "cos" | "s3" => "manifest",
        _ => "webdav",
    }
}

/// 判断 IP 是否属于禁止在默认模式下访问的内网/本机/元数据地址（SSRF 防护）。
fn ip_is_forbidden(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local() // 169.254.0.0/16（含云元数据 169.254.169.254）
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || o[0] == 0
                // 100.64.0.0/10 运营商级 NAT
                || (o[0] == 100 && (o[1] & 0xC0) == 64)
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return ip_is_forbidden(IpAddr::V4(v4));
            }
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (v6.segments()[0] & 0xfe00) == 0xfc00 // fc00::/7 ULA
                || (v6.segments()[0] & 0xffc0) == 0xfe80 // fe80::/10 link-local
        }
    }
}

/// 云元数据地址：无论用户是否显式开启 `allow_private_lan`，这些地址永远硬禁止，绝无例外。
fn ip_is_cloud_metadata(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            // 169.254.0.0/16 整段 link-local（含 AWS/GCP/Azure/阿里云 169.254.169.254）
            v4.is_link_local()
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return ip_is_cloud_metadata(IpAddr::V4(v4));
            }
            let seg = v6.segments();
            // fe80::/10 link-local（含 AWS IPv6 元数据 fe80:ec2::254 等）
            (seg[0] & 0xffc0) == 0xfe80
                // AWS IPv6 元数据固定地址 fd00:ec2::254
                || v6 == std::net::Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x254)
        }
    }
}

/// 把主机名字面量规范化：去空白/方括号/末尾根域点 `.` 并小写。
fn normalize_host_literal(host: &str) -> String {
    host.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

/// 云元数据主机名字面量（永远硬禁止，包括末尾带 `.` 的 FQDN 变体）。
fn host_is_cloud_metadata_literal(host: &str) -> bool {
    let h = normalize_host_literal(host);
    if h.is_empty()
        || h == "metadata"
        || h == "metadata.google.internal"
        || h.ends_with(".metadata.google.internal")
    {
        return true;
    }
    if let Ok(ip) = h.parse::<IpAddr>() {
        return ip_is_cloud_metadata(ip);
    }
    if let Ok(n) = h.parse::<u32>() {
        return ip_is_cloud_metadata(IpAddr::V4(std::net::Ipv4Addr::from(n)));
    }
    if let Some(hex) = h.strip_prefix("0x") {
        if let Ok(n) = u32::from_str_radix(hex, 16) {
            return ip_is_cloud_metadata(IpAddr::V4(std::net::Ipv4Addr::from(n)));
        }
    }
    false
}

/// 按模式判定 IP 是否禁止：云元数据永远禁止；默认模式额外禁止全部本机/内网地址；
/// 显式 `allow_private_lan=true` 时放行回环/私网/ULA（OpenList、局域网 NAS），仍拒绝
/// 未指定/组播/广播/0.0.0.0 等异常地址。
fn ip_is_forbidden_with(ip: IpAddr, allow_private_lan: bool) -> bool {
    if ip_is_cloud_metadata(ip) {
        return true;
    }
    if !allow_private_lan {
        return ip_is_forbidden(ip);
    }
    match ip {
        IpAddr::V4(v4) => {
            v4.is_unspecified() || v4.is_broadcast() || v4.is_multicast() || v4.octets()[0] == 0
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return ip_is_forbidden_with(IpAddr::V4(v4), allow_private_lan);
            }
            v6.is_unspecified() || v6.is_multicast()
        }
    }
}

/// 字面量级校验（同步）：userinfo 凭据、非 http(s)、按模式禁用主机名/内网地址、云元数据硬禁。
fn host_is_forbidden_literal(host: &str, allow_private_lan: bool) -> bool {
    if host_is_cloud_metadata_literal(host) {
        return true;
    }
    let h = normalize_host_literal(host);
    if !allow_private_lan && (h == "localhost" || h.ends_with(".localhost")) {
        return true;
    }
    if let Ok(ip) = h.parse::<IpAddr>() {
        return ip_is_forbidden_with(ip, allow_private_lan);
    }
    // 十进制/十六进制 IP 变体（如 2130706433、0x7f000001）常被用于绕过字面量黑名单
    if let Ok(n) = h.parse::<u32>() {
        return ip_is_forbidden_with(IpAddr::V4(std::net::Ipv4Addr::from(n)), allow_private_lan);
    }
    if let Some(hex) = h.strip_prefix("0x") {
        if let Ok(n) = u32::from_str_radix(hex, 16) {
            return ip_is_forbidden_with(
                IpAddr::V4(std::net::Ipv4Addr::from(n)),
                allow_private_lan,
            );
        }
    }
    false
}

/// 校验并规范化远端 URL（纯语法层，不触发 DNS）。
fn validate_remote_url(raw: &str, allow_private_lan: bool) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let parsed = reqwest::Url::parse(trimmed).map_err(|_| {
        "远端地址格式无效，请输入完整的 http:// 或 https:// 地址（如 https://example.com/dav/patents）"
            .to_string()
    })?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("远端同步仅支持 http:// 或 https:// 协议".to_string());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(
            "远端地址中不得内嵌用户名/密码，请使用独立的账号密码或 Token 配置项".to_string(),
        );
    }
    let Some(host) = parsed.host_str() else {
        return Err("远端地址缺少主机名".to_string());
    };
    if host_is_cloud_metadata_literal(host) {
        return Err(format!(
            "禁止访问云元数据地址（{host}）：该地址无论是否开启允许局域网均永远禁用"
        ));
    }
    if host_is_forbidden_literal(host, allow_private_lan) {
        return Err(if allow_private_lan {
            format!("禁止访问异常/保留地址（{host}）")
        } else {
            format!("默认模式禁止访问本机/内网/元数据地址（{host}），请使用公网地址，或显式开启 allow_private_lan 访问局域网设备")
        });
    }
    Ok(trimmed.to_string())
}

/// 抹去 URL 中的 userinfo / query / fragment，避免带签名参数的直链被写进错误消息或日志。
fn redact_url(url: &reqwest::Url) -> String {
    let host = url.host_str().unwrap_or("");
    match url.port() {
        Some(p) => format!("{}://{}:{}{}", url.scheme(), host, p, url.path()),
        None => format!("{}://{}{}", url.scheme(), host, url.path()),
    }
}

/// 对原始 URL 字符串脱敏（解析失败时退化为手工剥离 `?query` / `#fragment`）。
fn redact_url_str(raw: &str) -> String {
    match reqwest::Url::parse(raw.trim()) {
        Ok(u) => redact_url(&u),
        Err(_) => raw.split(['?', '#']).next().unwrap_or("").to_string(),
    }
}

/// DNS 解析并二次校验（防 `evil.com -> 127.0.0.1` / `169.254.169.254` 的 DNS rebinding / 重绑定绕过），
/// 对整个解析结果集合做全量检查（任一禁用地址即拒绝），并返回 `(主机名, 已校验地址列表)`。
/// 云元数据地址无论 `allow_private_lan` 是否开启永远硬禁止；未开启时额外拒绝全部本机/内网地址。
/// 调用方必须用 [`build_pinned_remote_http_client`] 把本次连接钉死在这批地址上，杜绝校验后再次解析被重绑定。
async fn resolve_remote_host_addrs(
    url: &reqwest::Url,
    allow_private_lan: bool,
) -> Result<(String, Vec<std::net::SocketAddr>), String> {
    let Some(host) = url.host_str() else {
        return Err("远端地址缺少主机名".to_string());
    };
    let host = host.to_string();
    if host_is_cloud_metadata_literal(&host) {
        return Err(format!(
            "禁止访问云元数据地址（{host}）：该地址无论是否开启允许局域网均永远禁用"
        ));
    }
    if host_is_forbidden_literal(&host, allow_private_lan) {
        return Err(if allow_private_lan {
            format!("禁止访问异常/保留地址（{host}）")
        } else {
            format!("默认模式禁止访问本机/内网/元数据地址（{host}）")
        });
    }
    let port = url.port_or_known_default().unwrap_or(443);
    let host_for_lookup = normalize_host_literal(&host);
    let addrs: Vec<std::net::SocketAddr> =
        tokio::net::lookup_host((host_for_lookup.as_str(), port))
            .await
            .map_err(|_| format!("无法解析远端主机名: {host}"))?
            .collect();
    if addrs.is_empty() {
        return Err(format!("远端主机名没有可用解析地址: {host}"));
    }
    for addr in &addrs {
        if ip_is_forbidden_with(addr.ip(), allow_private_lan) {
            let reason = if ip_is_cloud_metadata(addr.ip()) {
                "云元数据地址（永远禁止）"
            } else if allow_private_lan {
                "异常/保留地址"
            } else {
                "内网/本机/元数据地址"
            };
            return Err(format!(
                "拒绝访问解析到{reason}的主机（{host} -> {}）",
                addr.ip()
            ));
        }
    }
    Ok((host, addrs))
}

/// 校验重定向目标：仅允许 http/https、不得内嵌凭据、不得包含反斜杠逃逸或 https->http 降级。
fn validate_redirect_target(current: &reqwest::Url, next: &reqwest::Url) -> Result<(), String> {
    if !matches!(next.scheme(), "http" | "https") {
        return Err(format!("拒绝重定向到非 HTTP(S) 协议: {}", next.scheme()));
    }
    if !next.username().is_empty() || next.password().is_some() {
        return Err("拒绝重定向到内嵌用户名/密码的地址".to_string());
    }
    let next_lower = next.as_str().to_ascii_lowercase();
    if next_lower.contains('\\') || next_lower.contains("%5c") {
        return Err("拒绝重定向地址包含反斜杠路径逃逸".to_string());
    }
    if current.scheme() == "https" && next.scheme() == "http" {
        return Err(format!(
            "拒绝 HTTPS 到 HTTP 的降级重定向（同端口 {} -> {} 亦禁止）",
            current
                .port_or_known_default()
                .map(|p| p.to_string())
                .unwrap_or_default(),
            next.port_or_known_default()
                .map(|p| p.to_string())
                .unwrap_or_default()
        ));
    }
    Ok(())
}

fn host_port_key(url: &reqwest::Url) -> (String, Option<u16>) {
    (
        url.host_str().unwrap_or("").to_ascii_lowercase(),
        url.port_or_known_default(),
    )
}

fn remote_http_client_builder(bypass_proxy: bool) -> reqwest::ClientBuilder {
    let mut builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(180))
        .user_agent(concat!("InnoForge/", env!("CARGO_PKG_VERSION")));
    if bypass_proxy {
        builder = builder.no_proxy();
    }
    builder
}

fn build_remote_http_client(bypass_proxy: bool) -> Result<reqwest::Client, String> {
    remote_http_client_builder(bypass_proxy)
        .build()
        .map_err(|e| format!("初始化远端 HTTP 客户端失败: {e}"))
}

/// 为单次请求构建固定 DNS 解析结果的客户端（`resolve_to_addrs`）：把 host 钉死到已校验的公网地址集合，
/// 防止“校验时 DNS 返回公网 IP、建连时重绑定到 127.0.0.1 / 169.254.169.254”的 TOCTOU 绕过。
fn build_pinned_remote_http_client(
    bypass_proxy: bool,
    host: &str,
    addrs: &[std::net::SocketAddr],
) -> Result<reqwest::Client, String> {
    remote_http_client_builder(bypass_proxy)
        .resolve_to_addrs(host, addrs)
        .build()
        .map_err(|e| format!("初始化远端 HTTP 客户端失败: {e}"))
}

/// 发起带安全重定向跟随的 HTTP 请求：同源跳转保留认证头，跨域名跳转（如 OpenList -> 天翼云 CDN 302 直链）
/// 自动剥离 Basic/Bearer 认证头，绝不向第三方 CDN 域名泄漏用户口令。
///
/// 每一跳都先解析并按模式校验地址（云元数据永远硬禁），再用 `resolve_to_addrs` 构建钉死该批地址的
/// 客户端发请求（防 DNS 重绑定 TOCTOU）；重定向到新主机时重新解析+校验+钉死。
#[allow(clippy::too_many_arguments)]
async fn send_with_safe_redirects(
    _client: &reqwest::Client,
    method: reqwest::Method,
    initial_url: &str,
    auth: &RemoteAuth,
    extra_headers: &[(&str, &str)],
    body_bytes: Option<Vec<u8>>,
    allow_private: bool,
    bypass_proxy: bool,
) -> Result<(reqwest::Response, reqwest::Url), String> {
    // 语法基线校验（userinfo/协议/host）：逐跳解析时还会再做完整的字面量 + DNS 校验。
    let _ = validate_remote_url(initial_url, allow_private)?;
    let origin_url =
        reqwest::Url::parse(initial_url.trim()).map_err(|_| "远端地址格式无效".to_string())?;
    let origin_hp = host_port_key(&origin_url);
    let mut current_url = origin_url;
    let mut current_method = method;

    for _hop in 0..=MAX_REDIRECT_HOPS {
        // 每一跳都重新解析并全量校验地址，再用 resolve_to_addrs 把连接钉死在这批 IP 上。
        let (host, addrs) = resolve_remote_host_addrs(&current_url, allow_private).await?;
        let hop_client = build_pinned_remote_http_client(bypass_proxy, &host, &addrs)?;
        let mut req = hop_client.request(current_method.clone(), current_url.clone());
        let same_origin = host_port_key(&current_url) == origin_hp;
        if same_origin {
            if !auth.token.trim().is_empty() {
                req = req.bearer_auth(auth.token.trim());
            } else if !auth.username.trim().is_empty() || !auth.password.is_empty() {
                req = req.basic_auth(auth.username.trim(), Some(auth.password.as_str()));
            }
            for (k, v) in extra_headers {
                req = req.header(*k, *v);
            }
            if let Some(ref payload) = body_bytes {
                req = req.body(payload.clone());
            }
        }

        let resp = req.send().await.map_err(|e| {
            format!(
                "请求远端失败 ({}): {}",
                redact_url(&current_url),
                e.without_url()
            )
        })?;

        let status = resp.status();
        if matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308) {
            let Some(loc) = resp.headers().get(reqwest::header::LOCATION) else {
                return Ok((resp, current_url));
            };
            let loc_str = loc
                .to_str()
                .map_err(|_| "远端重定向 Location 头包含非法字符".to_string())?;
            if loc_str.contains('\\')
                || loc_str.to_ascii_lowercase().contains("%5c")
                || loc_str.contains('\0')
            {
                return Err("拒绝重定向地址包含反斜杠路径逃逸".to_string());
            }
            let next_url = current_url
                .join(loc_str)
                .map_err(|_| "解析重定向地址失败（Location 头非法）".to_string())?;
            validate_redirect_target(&current_url, &next_url)?;
            if status.as_u16() == 303 {
                current_method = reqwest::Method::GET;
            }
            current_url = next_url;
            continue;
        }

        return Ok((resp, current_url));
    }

    Err(format!("远端重定向超过 {MAX_REDIRECT_HOPS} 次上限"))
}

/// 有界读取响应正文（清单/WebDAV XML）：流式累加，超过上限立即中止，
/// 避免恶意/异常远端的超大响应体把内存打满。
async fn read_response_text_bounded(
    resp: reqwest::Response,
    max_bytes: usize,
) -> Result<String, String> {
    let mut stream = resp.bytes_stream();
    let mut buf: Vec<u8> = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("读取远端响应流失败: {}", e.without_url()))?;
        if buf.len().saturating_add(chunk.len()) > max_bytes {
            return Err(format!(
                "远端响应体超过 {} MiB 安全上限",
                max_bytes / (1024 * 1024)
            ));
        }
        buf.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DavItem {
    href: String,
    is_dir: bool,
    size: Option<u64>,
    last_modified: String,
    etag: String,
}

fn unescape_xml_entities(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

/// 在 XML 片段中提取指定本地标签名的首个内部文本（忽略命名空间前缀与大小写，禁止裸字节切片）。
fn extract_xml_tag_text(block: &str, local_name: &str) -> Option<String> {
    let lower = block.to_ascii_lowercase();
    let target = local_name.to_ascii_lowercase();
    let mut search_from = 0usize;

    while let Some(rel_lt) = lower.get(search_from..)?.find('<') {
        let open_pos = search_from + rel_lt;
        let after_lt = open_pos + 1;
        let rest = lower.get(after_lt..)?;
        if rest.starts_with('/') || rest.starts_with('!') || rest.starts_with('?') {
            search_from = after_lt;
            continue;
        }
        let rel_gt = rest.find('>')?;
        let tag_header = rest.get(..rel_gt)?;
        let self_closing = tag_header.trim_end().ends_with('/');
        let tag_name_full = tag_header
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches('/');
        let tag_local = tag_name_full
            .rsplit_once(':')
            .map(|(_, l)| l)
            .unwrap_or(tag_name_full);

        let content_start = after_lt + rel_gt + 1;
        if tag_local == target {
            if self_closing {
                return Some(String::new());
            }
            let close_pat_a = format!("</{tag_name_full}>");
            let close_pat_b = format!("</{target}>");
            let tail = lower.get(content_start..)?;
            let rel_close = tail
                .find(&close_pat_a)
                .or_else(|| tail.find(&close_pat_b))?;
            let raw_val = block.get(content_start..content_start + rel_close)?;
            return Some(unescape_xml_entities(raw_val.trim()));
        }
        search_from = content_start;
    }
    None
}

/// 拆分 WebDAV `multistatus` XML 中的 `<*:response>...</*:response>` 条目并提取基础元数据。
fn parse_webdav_multistatus_xml(xml: &str) -> Vec<DavItem> {
    let lower = xml.to_ascii_lowercase();
    let mut items = Vec::new();
    let mut cursor = 0usize;

    while let Some(tail) = lower.get(cursor..) {
        let Some(rel_lt) = tail.find('<') else {
            break;
        };
        let open_pos = cursor + rel_lt;
        let Some(after_lt_slice) = lower.get(open_pos + 1..) else {
            break;
        };
        let Some(rel_gt) = after_lt_slice.find('>') else {
            break;
        };
        let Some(tag_header) = after_lt_slice.get(..rel_gt) else {
            break;
        };
        let tag_name_full = tag_header
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches('/');
        let tag_local = tag_name_full
            .rsplit_once(':')
            .map(|(_, l)| l)
            .unwrap_or(tag_name_full);

        let body_start = open_pos + 1 + rel_gt + 1;
        if !tag_name_full.starts_with('/') && tag_local == "response" {
            let close_a = format!("</{tag_name_full}>");
            let close_b = "</response>";
            if let Some(after_body) = lower.get(body_start..) {
                if let Some(rel_end) = after_body
                    .find(&close_a)
                    .or_else(|| after_body.find(close_b))
                {
                    if let Some(block) = xml.get(body_start..body_start + rel_end) {
                        if let Some(href) = extract_xml_tag_text(block, "href") {
                            let resourcetype =
                                extract_xml_tag_text(block, "resourcetype").unwrap_or_default();
                            let rt_lower = resourcetype.to_ascii_lowercase();
                            let is_dir = rt_lower.contains("collection")
                                || (href.ends_with('/')
                                    && extract_xml_tag_text(block, "getcontentlength").is_none());
                            let size = extract_xml_tag_text(block, "getcontentlength")
                                .and_then(|s| s.trim().parse::<u64>().ok());
                            let last_modified =
                                extract_xml_tag_text(block, "getlastmodified").unwrap_or_default();
                            let etag = extract_xml_tag_text(block, "getetag")
                                .unwrap_or_default()
                                .trim_matches('"')
                                .to_string();
                            items.push(DavItem {
                                href,
                                is_dir,
                                size,
                                last_modified,
                                etag,
                            });
                        }
                    }
                    cursor = body_start + rel_end + close_b.len();
                    continue;
                }
            }
        }
        cursor = body_start;
    }
    items
}

fn dedup_remote_table_entries(entries: Vec<RemoteFileEntry>) -> (Vec<RemoteFileEntry>, usize) {
    let mut best_rank: HashMap<String, u8> = HashMap::new();
    for entry in &entries {
        if entry.kind == SyncFileKind::Table {
            if let Some((stem, rank)) = table_dedup_stem_and_rank(&entry.rel_path) {
                let cur = best_rank.entry(stem).or_insert(0);
                if rank > *cur {
                    *cur = rank;
                }
            }
        }
    }
    if best_rank.is_empty() {
        return (entries, 0);
    }
    let mut kept = Vec::with_capacity(entries.len());
    let mut deduped = 0usize;
    for entry in entries {
        if entry.kind == SyncFileKind::Table {
            if let Some((stem, rank)) = table_dedup_stem_and_rank(&entry.rel_path) {
                if best_rank.get(&stem).is_some_and(|best| rank < *best) {
                    deduped += 1;
                    continue;
                }
            }
        }
        kept.push(entry);
    }
    (kept, deduped)
}

fn path_has_skipped_segment(rel_path: &str) -> bool {
    let parts: Vec<&str> = rel_path.split('/').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return true;
    }
    for dir_seg in parts.iter().take(parts.len().saturating_sub(1)) {
        if should_skip_sync_dir(dir_seg) {
            return true;
        }
    }
    let filename = parts.last().copied().unwrap_or("");
    is_temp_download_filename(filename)
}

/// 递归枚举 WebDAV 目录中的可同步专利文件（最多 4 层、4000 个去重后文件，自动跳过 `work_*` 与临时文件并去重）。
async fn discover_webdav_files(
    client: &reqwest::Client,
    root_url_str: &str,
    auth: &RemoteAuth,
    allow_private: bool,
    bypass_proxy: bool,
) -> Result<(Vec<RemoteFileEntry>, usize), String> {
    let normalized_root = if root_url_str.ends_with('/') {
        root_url_str.to_string()
    } else {
        format!("{root_url_str}/")
    };
    let root_url =
        reqwest::Url::parse(&normalized_root).map_err(|e| format!("WebDAV 地址解析失败: {e}"))?;
    let root_path_decoded = urlencoding::decode(root_url.path())
        .map(|c| c.into_owned())
        .unwrap_or_else(|_| root_url.path().to_string());
    let root_prefix = root_path_decoded.trim_end_matches('/').to_string();

    let propfind_method = reqwest::Method::from_bytes(b"PROPFIND")
        .map_err(|e| format!("构造 PROPFIND 方法失败: {e}"))?;
    let propfind_body = br#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getcontentlength/><d:getlastmodified/><d:getetag/></d:prop></d:propfind>"#.to_vec();

    let mut queue: Vec<(reqwest::Url, usize)> = vec![(root_url.clone(), 0)];
    let mut visited: HashSet<String> = HashSet::new();
    let mut found: Vec<RemoteFileEntry> = Vec::new();

    while let Some((dir_url, depth)) = queue.pop() {
        if found.len() >= MAX_REMOTE_RAW_FILES {
            break;
        }
        let dir_key = dir_url.path().trim_end_matches('/').to_string();
        if !visited.insert(dir_key.clone()) {
            continue;
        }

        let (resp, resolved_dir_url) = send_with_safe_redirects(
            client,
            propfind_method.clone(),
            dir_url.as_str(),
            auth,
            &[
                ("Depth", "1"),
                ("Content-Type", "application/xml; charset=utf-8"),
            ],
            Some(propfind_body.clone()),
            allow_private,
            bypass_proxy,
        )
        .await?;

        let status = resp.status();
        if !status.is_success() && status.as_u16() != 207 {
            let hint = match status.as_u16() {
                401 | 403 => "（认证失败或无只读权限，请检查 WebDAV 账号/密码/Token 或基本路径权限）",
                404 => "（目录不存在，请检查路径是否包含 /dav/...）",
                405 => "（目标地址不支持 WebDAV PROPFIND，若是 R2/OSS 直链请切换为「HTTP 清单订阅」模式）",
                _ => "",
            };
            return Err(format!("WebDAV PROPFIND 返回 HTTP {status}{hint}"));
        }

        let xml_body = read_response_text_bounded(resp, MAX_WEBDAV_XML_BYTES).await?;
        let dav_items = parse_webdav_multistatus_xml(&xml_body);
        let cur_decoded = urlencoding::decode(resolved_dir_url.path())
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| resolved_dir_url.path().to_string());
        let cur_trimmed = cur_decoded.trim_end_matches('/');

        for item in dav_items {
            if found.len() >= MAX_REMOTE_RAW_FILES {
                break;
            }
            // 反斜杠路径逃逸（`..\`、编码 `%5c`）：WHATWG URL 解析会把 `\` 当 `/` 归一化，
            // 必须在 join 之前显式丢弃，避免绕过 `..` 段检查逃出根前缀。
            let href_lower = item.href.to_ascii_lowercase();
            if item.href.contains('\\') || item.href.contains('\0') || href_lower.contains("%5c") {
                continue;
            }
            let Ok(item_url) = resolved_dir_url.join(&item.href) else {
                continue;
            };
            // 防恶意 DAV 响应把 href 指向内网/其他主机或非 HTTP(S) 协议
            if !matches!(item_url.scheme(), "http" | "https")
                || host_port_key(&item_url) != host_port_key(&root_url)
            {
                continue;
            }
            let item_path_raw = item_url.path();
            if item_path_raw.split('/').any(|seg| seg == "..") {
                continue;
            }
            let item_path_decoded = urlencoding::decode(item_url.path())
                .map(|c| c.into_owned())
                .unwrap_or_else(|_| item_url.path().to_string());
            let item_trimmed = item_path_decoded.trim_end_matches('/');

            // 跳过当前目录自身
            if item_trimmed == cur_trimmed || item_trimmed.is_empty() {
                continue;
            }
            // 根前缀边界校验：不仅防 `..`，还防 `/dav/patents-secret/x` 这类字符串前缀越界命中
            let rel = if !root_prefix.is_empty() {
                let Some(rest) = item_trimmed.strip_prefix(&root_prefix) else {
                    continue;
                };
                if !rest.is_empty() && !rest.starts_with('/') {
                    continue;
                }
                rest.trim_start_matches('/').to_string()
            } else {
                item_trimmed.trim_start_matches('/').to_string()
            };
            if rel.is_empty() || rel.contains('\\') || rel.split(['/', '\\']).any(|seg| seg == "..")
            {
                continue;
            }
            if rel.is_empty() {
                continue;
            }

            if item.is_dir {
                let dir_name = rel.rsplit('/').next().unwrap_or(&rel);
                if depth < MAX_REMOTE_DEPTH && !should_skip_sync_dir(dir_name) {
                    let mut next_url = item_url.clone();
                    if !next_url.path().ends_with('/') {
                        let new_path = format!("{}/", next_url.path());
                        next_url.set_path(&new_path);
                    }
                    queue.push((next_url, depth + 1));
                }
                continue;
            }

            if path_has_skipped_segment(&rel) {
                continue;
            }
            let filename = rel.rsplit('/').next().unwrap_or(&rel);
            let Some(kind) = classify_sync_filename(filename) else {
                continue;
            };
            if let Some(sz) = item.size {
                if sz == 0 || sz > MAX_REMOTE_FILE_BYTES {
                    continue;
                }
            }
            let sig = if !item.etag.is_empty() {
                format!("etag:{}:{}", item.size.unwrap_or(0), item.etag)
            } else {
                format!("lm:{}:{}", item.size.unwrap_or(0), item.last_modified)
            };
            found.push(RemoteFileEntry {
                rel_path: rel,
                download_url: item_url.to_string(),
                sig,
                size: item.size,
                kind,
                sha256: None,
            });
        }
    }

    found.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    let (mut deduped, deduped_pairs) = dedup_remote_table_entries(found);
    deduped.truncate(MAX_REMOTE_FILES);
    Ok((deduped, deduped_pairs))
}

/// 解析 HTTP(S) 清单 JSON（兼容 `{ "files": [...] }` 与顶层数组 `[...]`，适用于 R2 / OSS / COS / MinIO / 静态站）。
fn parse_remote_manifest_json(
    manifest_url: &reqwest::Url,
    json_val: &Value,
    allow_private: bool,
) -> Result<(Vec<RemoteFileEntry>, usize), String> {
    let arr = if let Some(list) = json_val.get("files").and_then(Value::as_array) {
        list
    } else if let Some(list) = json_val.as_array() {
        list
    } else {
        return Err("清单 JSON 格式无效：需要包含 `files` 数组或顶层文件数组".to_string());
    };

    let mut entries = Vec::new();
    for item in arr {
        if entries.len() >= MAX_REMOTE_RAW_FILES {
            break;
        }
        let raw_path = item
            .get("path")
            .or_else(|| item.get("name"))
            .or_else(|| item.get("key"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let explicit_url = item
            .get("url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let rel = raw_path
            .replace('\\', "/")
            .trim_start_matches('/')
            .to_string();
        if rel.is_empty() || rel.contains("..") || path_has_skipped_segment(&rel) {
            continue;
        }
        let filename = rel.rsplit('/').next().unwrap_or(&rel);
        let Some(kind) = classify_sync_filename(filename) else {
            continue;
        };
        let size = item.get("size").and_then(Value::as_u64);
        if let Some(sz) = size {
            if sz == 0 || sz > MAX_REMOTE_FILE_BYTES {
                continue;
            }
        }

        let download_url = if let Some(u) = explicit_url {
            match reqwest::Url::parse(u) {
                Ok(parsed) if matches!(parsed.scheme(), "http" | "https") => parsed.to_string(),
                _ => match manifest_url.join(u) {
                    Ok(joined) => joined.to_string(),
                    Err(_) => continue,
                },
            }
        } else {
            match manifest_url.join(&rel) {
                Ok(joined) => joined.to_string(),
                Err(_) => continue,
            }
        };
        // 清单内的直链同样受 SSRF 防护约束：显式拒绝内嵌凭据与字面量内网/本机/元数据地址
        // （域名解析级检查在真正发起请求时由 validate_remote_host_resolved 二次执行）。
        let Ok(parsed_dl) = reqwest::Url::parse(&download_url) else {
            continue;
        };
        let host_forbidden = parsed_dl
            .host_str()
            .is_none_or(|h| host_is_forbidden_literal(h, allow_private));
        if !matches!(parsed_dl.scheme(), "http" | "https")
            || !parsed_dl.username().is_empty()
            || parsed_dl.password().is_some()
            || host_forbidden
        {
            continue;
        }

        let sha = item
            .get("sha256")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let etag = item
            .get("etag")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim_matches('"');
        let mtime = item
            .get("mtime")
            .and_then(|v| {
                v.as_u64()
                    .map(|n| n.to_string())
                    .or_else(|| v.as_str().map(str::to_string))
            })
            .unwrap_or_default();
        let sig = if !sha.is_empty() {
            format!("sha256:{}:{sha}", size.unwrap_or(0))
        } else if !etag.is_empty() {
            format!("etag:{}:{etag}", size.unwrap_or(0))
        } else {
            format!("mt:{}:{mtime}", size.unwrap_or(0))
        };

        entries.push(RemoteFileEntry {
            rel_path: rel,
            download_url,
            sig,
            size,
            kind,
            sha256: if sha.is_empty() {
                None
            } else {
                Some(sha.to_ascii_lowercase())
            },
        });
    }

    entries.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    let (mut deduped, deduped_pairs) = dedup_remote_table_entries(entries);
    deduped.truncate(MAX_REMOTE_FILES);
    Ok((deduped, deduped_pairs))
}

async fn discover_manifest_files(
    client: &reqwest::Client,
    raw_url: &str,
    auth: &RemoteAuth,
    allow_private: bool,
    bypass_proxy: bool,
) -> Result<(Vec<RemoteFileEntry>, usize), String> {
    let trimmed = raw_url.trim();
    let candidates: Vec<String> = if trimmed.to_ascii_lowercase().ends_with(".json") {
        vec![trimmed.to_string()]
    } else {
        let base = trimmed.trim_end_matches('/');
        vec![
            format!("{base}/innoforge-feed.json"),
            format!("{base}/manifest.json"),
        ]
    };

    let mut last_err = String::new();
    for cand in candidates {
        // 错误消息/日志中的候选地址必须脱敏，绝不能把订阅链接里的签名/Token 查询参数写出去
        let cand_safe = redact_url_str(&cand);
        let (resp, final_url) = send_with_safe_redirects(
            client,
            reqwest::Method::GET,
            &cand,
            auth,
            &[("Accept", "application/json")],
            None,
            allow_private,
            bypass_proxy,
        )
        .await?;

        if resp.status().is_success() {
            let text = read_response_text_bounded(resp, MAX_MANIFEST_BYTES).await?;
            let json_val: Value = serde_json::from_str(&text)
                .map_err(|e| format!("解析远端清单 JSON 失败 ({cand_safe}): {e}"))?;
            return parse_remote_manifest_json(&final_url, &json_val, allow_private);
        }
        last_err = format!("GET {cand_safe} 返回 HTTP {}", resp.status());
        if resp.status().as_u16() == 401 || resp.status().as_u16() == 403 {
            return Err(format!(
                "{last_err}（认证失败，请检查只读 Token 或 Basic 账号密码）"
            ));
        }
    }

    Err(format!(
        "无法读取远端清单（{last_err}）；请确认已上传 innoforge-feed.json 或改用 WebDAV 模式"
    ))
}

async fn discover_remote_files(
    client: &reqwest::Client,
    mode: &str,
    url: &str,
    auth: &RemoteAuth,
    allow_private: bool,
    bypass_proxy: bool,
) -> Result<(Vec<RemoteFileEntry>, usize), String> {
    if normalize_remote_mode(mode) == "manifest" {
        discover_manifest_files(client, url, auth, allow_private, bypass_proxy).await
    } else {
        discover_webdav_files(client, url, auth, allow_private, bypass_proxy).await
    }
}

/// 一次性可丢弃临时文件守卫（下载完单文件并流式写库后立即自动删除，绝不残留垃圾文件）。
#[derive(Debug)]
struct TempFileGuard {
    path: PathBuf,
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// 将远端文件流式下载到一次性临时文件（支持跨域名 302 直链、大小红线校验与随时取消）。
#[allow(clippy::too_many_arguments)]
async fn stream_download_to_temp(
    client: &reqwest::Client,
    url: &str,
    filename_hint: &str,
    auth: &RemoteAuth,
    cancel: &AtomicBool,
    expected_sha256: Option<&str>,
    allow_private: bool,
    bypass_proxy: bool,
    mut on_bytes: impl FnMut(u64),
) -> Result<(TempFileGuard, u64), String> {
    let (resp, _) = send_with_safe_redirects(
        client,
        reqwest::Method::GET,
        url,
        auth,
        &[],
        None,
        allow_private,
        bypass_proxy,
    )
    .await?;
    if !resp.status().is_success() {
        return Err(format!("下载返回 HTTP {}", resp.status()));
    }
    if let Some(len) = resp.content_length() {
        if len > MAX_REMOTE_FILE_BYTES {
            return Err(format!(
                "文件大小 {} MB 超过单文件 {} MB 安全上限",
                len / (1024 * 1024),
                MAX_REMOTE_FILE_BYTES / (1024 * 1024)
            ));
        }
    }

    let safe_suffix: String = filename_hint
        .chars()
        .rev()
        .take(40)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    // 按 AGENTS.md 规范统一落项目专属临时目录 data/runtime-temp（不污染系统 /tmp）
    let tmp_dir = crate::common::project_temp_dir();
    let tmp_path = tmp_dir.join(format!(
        "innoforge_remote_{}_{}",
        uuid::Uuid::new_v4().simple(),
        safe_suffix
    ));
    let mut file = tokio::fs::File::create(&tmp_path)
        .await
        .map_err(|e| format!("创建临时下载文件失败: {e}"))?;
    let guard = TempFileGuard { path: tmp_path };

    let mut downloaded = 0u64;
    let mut hasher = Sha256::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk_res) = stream.next().await {
        if cancel.load(Ordering::Relaxed) {
            return Err("CANCELLED".to_string());
        }
        let chunk = chunk_res.map_err(|e| format!("读取远端数据流失败: {}", e.without_url()))?;
        downloaded = downloaded.saturating_add(chunk.len() as u64);
        if downloaded > MAX_REMOTE_FILE_BYTES {
            return Err(format!(
                "下载流超过单文件 {} MB 安全上限",
                MAX_REMOTE_FILE_BYTES / (1024 * 1024)
            ));
        }
        hasher.update(&chunk);
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("写入临时文件失败: {e}"))?;
        on_bytes(chunk.len() as u64);
    }
    file.flush()
        .await
        .map_err(|e| format!("刷新临时文件失败: {e}"))?;
    // 非空 sha256 必须校验：清单声明了摘要却下载到截断/被篡改内容时拒绝入库
    if let Some(expected) = expected_sha256.map(str::trim).filter(|s| !s.is_empty()) {
        let actual = format!("{:x}", hasher.finalize());
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(format!(
                "sha256 校验失败：清单声明 {}，实际下载 {}",
                expected, actual
            ));
        }
    }
    Ok((guard, downloaded))
}

#[allow(clippy::too_many_arguments)]
async fn execute_remote_sync_worker(
    db: Arc<crate::db::Database>,
    mode: String,
    url: String,
    auth: RemoteAuth,
    ipc_prefix: String,
    lightweight: bool,
    force: bool,
    cancel_flag: Arc<AtomicBool>,
    bypass_proxy: bool,
    update_global_job: bool,
    allow_private: bool,
) -> Result<Value, String> {
    let started_at = Instant::now();
    let client = build_remote_http_client(bypass_proxy)?;
    let (files, deduped_pairs) =
        discover_remote_files(&client, &mode, &url, &auth, allow_private, bypass_proxy).await?;

    let initial_free_mb = free_disk_mb_for_db(&db);
    if update_global_job {
        update_remote_sync_snapshot(|snap| {
            snap.state = "running".to_string();
            snap.mode = mode.clone();
            snap.url = url.clone();
            snap.files_done = 0;
            snap.files_total = files.len();
            snap.deduped_pair_files = deduped_pairs;
            snap.imported_files = 0;
            snap.skipped_unchanged_files = 0;
            snap.imported_patents = 0;
            snap.filtered_out = 0;
            snap.chunks = 0;
            snap.bytes_downloaded = 0;
            snap.rows_per_sec = 0;
            snap.free_disk_mb = initial_free_mb;
            snap.elapsed_secs = 0;
            snap.sample_numbers.clear();
            snap.errors.clear();
            snap.summary.clear();
        });
    }

    let prev_manifest_raw = db
        .get_setting(SETTING_REMOTE_MANIFEST)
        .ok()
        .flatten()
        .unwrap_or_default();
    let mut manifest: HashMap<String, String> =
        serde_json::from_str(&prev_manifest_raw).unwrap_or_default();

    let mut imported_files = 0usize;
    let mut skipped_unchanged_files = 0usize;
    let mut total_imported = 0usize;
    let mut total_filtered = 0usize;
    let mut total_chunks = 0usize;
    let mut total_bytes = 0u64;
    let mut sample_numbers: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut was_cancelled = false;
    let mut paused_disk_low_mb: Option<u64> = None;

    let options = PatentTableImportOptions {
        ipc_prefix: ipc_prefix.clone(),
        lightweight,
        source_tag: format!("remote_{mode}"),
    };

    for (idx, entry) in files.iter().enumerate() {
        if cancel_flag.load(Ordering::Relaxed) {
            was_cancelled = true;
            break;
        }
        let free_mb = free_disk_mb_for_db(&db);
        if let Some(mb) = free_mb {
            if mb < MIN_FREE_DISK_MB {
                paused_disk_low_mb = Some(mb);
                break;
            }
        }

        if update_global_job {
            update_remote_sync_snapshot(|snap| {
                snap.current_file = entry.rel_path.clone();
                snap.files_done = idx;
                snap.free_disk_mb = free_mb;
                snap.elapsed_secs = started_at.elapsed().as_secs();
            });
        }

        // #325：manifest key 纳入远端源 URL，切换订阅源后相同 rel_path 不再被误判未变更
        let manifest_key = format!("{}|{}|{}|{}", url, entry.rel_path, ipc_prefix, lightweight);
        if !force
            && manifest
                .get(&manifest_key)
                .is_some_and(|old| old == &entry.sig)
        {
            skipped_unchanged_files += 1;
            if update_global_job {
                update_remote_sync_snapshot(|snap| {
                    snap.files_done = idx + 1;
                    snap.skipped_unchanged_files = skipped_unchanged_files;
                });
            }
            continue;
        }

        let filename = entry
            .rel_path
            .rsplit('/')
            .next()
            .unwrap_or(&entry.rel_path)
            .to_string();

        let dl_res = stream_download_to_temp(
            &client,
            &entry.download_url,
            &filename,
            &auth,
            &cancel_flag,
            entry.sha256.as_deref(),
            allow_private,
            bypass_proxy,
            |delta| {
                total_bytes = total_bytes.saturating_add(delta);
                if update_global_job {
                    update_remote_sync_snapshot(|snap| {
                        snap.bytes_downloaded = total_bytes;
                        snap.elapsed_secs = started_at.elapsed().as_secs();
                    });
                }
            },
        )
        .await;

        let (tmp_guard, _sz) = match dl_res {
            Ok(v) => v,
            Err(e) if e == "CANCELLED" => {
                was_cancelled = true;
                break;
            }
            Err(e) => {
                errors.push(format!("{}: {e}", entry.rel_path));
                if update_global_job {
                    update_remote_sync_snapshot(|snap| {
                        snap.files_done = idx + 1;
                        snap.elapsed_secs = started_at.elapsed().as_secs();
                        snap.errors = errors.clone();
                    });
                }
                continue;
            }
        };

        let table_kind = table_ext_for_filename(&filename);
        let is_stream_jsonl = matches!(table_kind, Some(("jsonl", _)));
        let is_stream_csv = matches!(table_kind, Some(("csv" | "tsv", _)));
        let is_force_tab = matches!(table_kind, Some(("tsv", _)));
        let tmp_path = tmp_guard.path.clone();
        let db_w = db.clone();
        let opts_w = options.clone();
        let cancel_w = cancel_flag.clone();
        let filename_w = filename.clone();
        let rel_w = entry.rel_path.clone();

        if is_stream_jsonl || is_stream_csv {
            let base_imp = total_imported;
            let base_flt = total_filtered;
            let base_chk = total_chunks;
            let stream_res = tokio::task::spawn_blocking(move || {
                let mut acc_imp = base_imp;
                let mut acc_flt = base_flt;
                let mut acc_chk = base_chk;
                let mut on_batch = |imp: usize, flt: usize, chks: usize, smps: &[String]| {
                    acc_imp += imp;
                    acc_flt += flt;
                    acc_chk += chks;
                    if update_global_job {
                        let secs = started_at.elapsed().as_secs().max(1);
                        let rate = (acc_imp + acc_flt) / secs as usize;
                        update_remote_sync_snapshot(|snap| {
                            snap.imported_patents = acc_imp;
                            snap.filtered_out = acc_flt;
                            snap.chunks = acc_chk;
                            snap.rows_per_sec = rate;
                            snap.elapsed_secs = secs;
                            for s in smps {
                                if snap.sample_numbers.len() < 5 && !snap.sample_numbers.contains(s)
                                {
                                    snap.sample_numbers.push(s.clone());
                                }
                            }
                        });
                    }
                };
                if is_stream_jsonl {
                    sync_stream_jsonl_file(&db_w, &tmp_path, &opts_w, &cancel_w, &mut on_batch)
                } else {
                    sync_stream_csv_file(
                        &db_w,
                        &tmp_path,
                        is_force_tab,
                        &opts_w,
                        &cancel_w,
                        &mut on_batch,
                    )
                }
            })
            .await
            .map_err(|e| format!("流式入库线程异常: {e}"))?;

            drop(tmp_guard);
            match stream_res {
                Ok(out) => {
                    total_imported += out.imported;
                    total_filtered += out.filtered_out;
                    total_chunks += out.chunks;
                    for s in out.sample_numbers {
                        if sample_numbers.len() < 5 && !sample_numbers.contains(&s) {
                            sample_numbers.push(s);
                        }
                    }
                    if let Some(mb) = out.disk_low_mb {
                        paused_disk_low_mb = Some(mb);
                        break;
                    }
                    if out.cancelled {
                        was_cancelled = true;
                        break;
                    }
                    manifest.insert(manifest_key, entry.sig.clone());
                    if out.imported > 0 {
                        imported_files += 1;
                    }
                }
                Err(e) => {
                    errors.push(format!("{rel_w}: {e}"));
                }
            }
        } else {
            let parse_res: Result<(usize, usize, usize, Vec<String>, bool), String> =
                tokio::task::spawn_blocking(
                    move || -> Result<(usize, usize, usize, Vec<String>, bool), String> {
                        let bytes = std::fs::read(&tmp_path)
                            .map_err(|e| format!("读取临时文件失败: {e}"))?;
                        let parsed = parse_any_patent_bytes(&filename_w, &bytes, &opts_w)?;
                        if parsed.matched_patents.is_empty() {
                            return Ok((0usize, parsed.filtered_out, 0usize, Vec::new(), false));
                        }
                        let mut smps = Vec::new();
                        for p in &parsed.matched_patents {
                            if smps.len() >= 5 {
                                break;
                            }
                            let label = if !p.patent_number.is_empty() {
                                p.patent_number.clone()
                            } else {
                                p.title.clone()
                            };
                            if !label.is_empty() && !smps.contains(&label) {
                                smps.push(label);
                            }
                        }
                        let (imp, chks, cancelled) = db_w
                            .batch_import_patents_chunked(
                                &parsed.matched_patents,
                                opts_w.lightweight,
                                "char-tfidf-v2",
                                Some(&cancel_w),
                            )
                            .map_err(|e| format!("入库失败: {e}"))?;
                        Ok((imp, parsed.filtered_out, chks, smps, cancelled))
                    },
                )
                .await
                .map_err(|e| format!("远端解析线程异常: {e}"))?;

            drop(tmp_guard);
            match parse_res {
                Ok((imp, flt, chks, smps, cancelled)) => {
                    total_imported += imp;
                    total_filtered += flt;
                    total_chunks += chks;
                    for s in smps {
                        if sample_numbers.len() < 5 && !sample_numbers.contains(&s) {
                            sample_numbers.push(s);
                        }
                    }
                    if cancelled {
                        was_cancelled = true;
                        break;
                    }
                    manifest.insert(manifest_key, entry.sig.clone());
                    if imp > 0 {
                        imported_files += 1;
                    }
                }
                Err(e) => {
                    errors.push(format!("{rel_w}: {e}"));
                }
            }
        }

        if let Ok(manifest_json) = serde_json::to_string(&manifest) {
            let _ = db.set_settings_batch(&[(SETTING_REMOTE_MANIFEST, &manifest_json)]);
        }
        if update_global_job {
            let secs = started_at.elapsed().as_secs().max(1);
            let rate = (total_imported + total_filtered) / secs as usize;
            update_remote_sync_snapshot(|snap| {
                snap.files_done = idx + 1;
                snap.imported_files = imported_files;
                snap.skipped_unchanged_files = skipped_unchanged_files;
                snap.imported_patents = total_imported;
                snap.filtered_out = total_filtered;
                snap.chunks = total_chunks;
                snap.bytes_downloaded = total_bytes;
                snap.rows_per_sec = rate;
                snap.elapsed_secs = secs;
                snap.sample_numbers = sample_numbers.clone();
                snap.errors = errors.clone();
            });
        }
    }

    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let final_state = if let Some(mb) = paused_disk_low_mb {
        errors.insert(
            0,
            format!("磁盘剩余仅 {mb} MB（低于 {MIN_FREE_DISK_MB} MB 红线），已自动暂停远端同步"),
        );
        "paused_disk_low"
    } else if was_cancelled {
        "cancelled"
    } else {
        "done"
    };
    let state_prefix = match final_state {
        "paused_disk_low" => "⚠️ 磁盘空间不足已安全暂停：",
        "cancelled" => "⏹ 已手动停止（已完成文件断点已保留）：",
        _ => "",
    };
    let mb_dl = (total_bytes as f64) / (1024.0 * 1024.0);
    let summary = format!(
        "{state_prefix}远端扫描 {} 个文件：新增入库 {} 个（共 {} 件专利，过滤 {}），跳过未变更 {} 个（下载 {:.1} MB）",
        files.len(),
        imported_files,
        total_imported,
        total_filtered,
        skipped_unchanged_files,
        mb_dl
    );
    let manifest_json = serde_json::to_string(&manifest).unwrap_or_else(|_| "{}".to_string());
    let _ = db.set_settings_batch(&[
        (SETTING_REMOTE_MANIFEST, &manifest_json),
        (SETTING_REMOTE_LAST_AT, &now),
        (SETTING_REMOTE_LAST_SUMMARY, &summary),
    ]);

    let final_free_mb = free_disk_mb_for_db(&db);
    let elapsed_secs = started_at.elapsed().as_secs();
    let rate = (total_imported + total_filtered) / elapsed_secs.max(1) as usize;
    if update_global_job {
        update_remote_sync_snapshot(|snap| {
            snap.state = final_state.to_string();
            snap.current_file.clear();
            if final_state == "done" {
                snap.files_done = files.len();
            }
            snap.imported_files = imported_files;
            snap.skipped_unchanged_files = skipped_unchanged_files;
            snap.imported_patents = total_imported;
            snap.filtered_out = total_filtered;
            snap.chunks = total_chunks;
            snap.bytes_downloaded = total_bytes;
            snap.rows_per_sec = rate;
            snap.free_disk_mb = final_free_mb;
            snap.elapsed_secs = elapsed_secs;
            snap.sample_numbers = sample_numbers.clone();
            snap.summary = summary.clone();
            snap.errors = errors.clone();
        });
    }

    Ok(json!({
        "status": "ok",
        "state": final_state,
        "mode": mode,
        "url": url,
        "scanned_files": files.len(),
        "deduped_pair_files": deduped_pairs,
        "imported_files": imported_files,
        "skipped_unchanged_files": skipped_unchanged_files,
        "imported_patents": total_imported,
        "filtered_out": total_filtered,
        "chunks": total_chunks,
        "bytes_downloaded": total_bytes,
        "free_disk_mb": final_free_mb,
        "elapsed_secs": elapsed_secs,
        "sample_numbers": sample_numbers,
        "last_at": now,
        "summary": summary,
        "errors": errors,
    }))
}

fn load_remote_config_from_db(
    db: &crate::db::Database,
) -> (
    String,
    String,
    RemoteAuth,
    String,
    bool,
    u64,
    String,
    String,
    bool,
) {
    let settings = db
        .get_settings_subset(&[
            SETTING_REMOTE_MODE,
            SETTING_REMOTE_URL,
            SETTING_REMOTE_USERNAME,
            SETTING_REMOTE_PASSWORD,
            SETTING_REMOTE_TOKEN,
            SETTING_REMOTE_IPC_PREFIX,
            SETTING_REMOTE_LIGHTWEIGHT,
            SETTING_REMOTE_AUTO_MINS,
            SETTING_REMOTE_LAST_AT,
            SETTING_REMOTE_LAST_SUMMARY,
            SETTING_REMOTE_ALLOW_PRIVATE_LAN,
        ])
        .unwrap_or_default();
    let mode = settings
        .get(SETTING_REMOTE_MODE)
        .map(|s| normalize_remote_mode(s).to_string())
        .unwrap_or_else(|| "webdav".to_string());
    let url = settings
        .get(SETTING_REMOTE_URL)
        .cloned()
        .unwrap_or_default();
    let username = settings
        .get(SETTING_REMOTE_USERNAME)
        .cloned()
        .unwrap_or_default();
    let password = settings
        .get(SETTING_REMOTE_PASSWORD)
        .cloned()
        .unwrap_or_default();
    let token = settings
        .get(SETTING_REMOTE_TOKEN)
        .cloned()
        .unwrap_or_default();
    let ipc_prefix = settings
        .get(SETTING_REMOTE_IPC_PREFIX)
        .cloned()
        .unwrap_or_default();
    let lightweight = settings
        .get(SETTING_REMOTE_LIGHTWEIGHT)
        .map(|v| v == "1" || v == "true")
        .unwrap_or(true);
    let auto_mins = settings
        .get(SETTING_REMOTE_AUTO_MINS)
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map(normalize_auto_interval_mins)
        .unwrap_or(0);
    let last_at = settings
        .get(SETTING_REMOTE_LAST_AT)
        .cloned()
        .unwrap_or_default();
    let last_summary = settings
        .get(SETTING_REMOTE_LAST_SUMMARY)
        .cloned()
        .unwrap_or_default();
    let allow_private_lan = settings
        .get(SETTING_REMOTE_ALLOW_PRIVATE_LAN)
        .is_some_and(|v| v.trim() == "1" || v.trim().eq_ignore_ascii_case("true"));

    (
        mode,
        url,
        RemoteAuth {
            username,
            password,
            token,
        },
        ipc_prefix,
        lightweight,
        auto_mins,
        last_at,
        last_summary,
        allow_private_lan,
    )
}

/// 启动远端网盘/对象存储定时增量巡检循环（WebDAV / HTTP 清单通用，零开销跳过无更新周期）。
pub fn spawn_remote_auto_sync_loop(db: Arc<crate::db::Database>) {
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        let mut last_attempt: Option<Instant> = None;

        loop {
            // 若远端同步或本地大批量导库正在占用 SQLite 写锁，跳过本轮巡检避免双源写冲突与冗余读连接
            if current_remote_sync_snapshot().state == "running" || db.is_bulk_write_active() {
                tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                continue;
            }
            let db_cfg = db.clone();
            let cfg_res =
                tokio::task::spawn_blocking(move || load_remote_config_from_db(&db_cfg)).await;

            if let Ok((
                mode,
                url,
                auth,
                ipc_prefix,
                lightweight,
                auto_mins,
                _,
                _,
                allow_private_lan,
            )) = cfg_res
            {
                let due = auto_mins > 0
                    && !url.trim().is_empty()
                    && last_attempt
                        .map(|t| t.elapsed().as_secs() >= auto_mins.saturating_mul(60))
                        .unwrap_or(true);

                if due {
                    last_attempt = Some(Instant::now());
                    let disk_ok = free_disk_mb_for_db(&db)
                        .map(|mb| mb >= MIN_FREE_DISK_MB)
                        .unwrap_or(true);
                    if disk_ok {
                        let maybe_cancel = {
                            let mut guard = remote_sync_manager()
                                .lock()
                                .unwrap_or_else(|e| e.into_inner());
                            if guard.snapshot.state == "running" {
                                None
                            } else {
                                let new_cancel = Arc::new(AtomicBool::new(false));
                                guard.cancel_flag = new_cancel.clone();
                                guard.snapshot = RemoteSyncJobSnapshot {
                                    state: "running".to_string(),
                                    mode: mode.clone(),
                                    url: url.clone(),
                                    free_disk_mb: free_disk_mb_for_db(&db),
                                    ..Default::default()
                                };
                                Some(new_cancel)
                            }
                        };

                        if let Some(cancel_flag) = maybe_cancel {
                            let db_run = db.clone();
                            tokio::spawn(async move {
                                if let Err(err) = execute_remote_sync_worker(
                                    db_run,
                                    mode,
                                    url,
                                    auth,
                                    ipc_prefix,
                                    lightweight,
                                    false,
                                    cancel_flag,
                                    false,
                                    true,
                                    allow_private_lan,
                                )
                                .await
                                {
                                    update_remote_sync_snapshot(|snap| {
                                        snap.state = "error".to_string();
                                        snap.current_file.clear();
                                        snap.errors.push(err.clone());
                                        snap.summary = format!("远端自动同步失败: {err}");
                                    });
                                }
                            });
                        }
                    }
                }
            }

            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
    });
}

/// GET `/api/patents/remote-sync` — 读取多网盘远端订阅配置与实时任务快照（绝不回显明文密码或 Token）
pub async fn api_get_patent_remote_sync(State(s): State<AppState>) -> Json<Value> {
    let db = s.db.clone();
    let db_path = db.main_db_file_path();
    let (
        mode,
        url,
        auth,
        ipc_prefix,
        lightweight,
        auto_mins,
        last_at,
        last_summary,
        allow_private_lan,
        free_disk_mb,
    ) = tokio::task::spawn_blocking(move || {
        let (m, u, a, ipc, lw, auto, la, ls, allow_lan) = load_remote_config_from_db(&db);
        let free = db_path.as_deref().and_then(free_disk_mb_for_path);
        (m, u, a, ipc, lw, auto, la, ls, allow_lan, free)
    })
    .await
    .unwrap_or_else(|_| {
        (
            "webdav".to_string(),
            String::new(),
            RemoteAuth {
                username: String::new(),
                password: String::new(),
                token: String::new(),
            },
            String::new(),
            true,
            0,
            String::new(),
            String::new(),
            false,
            None,
        )
    });

    Json(json!({
        "status": "ok",
        "mode": mode,
        "url": url,
        "username": auth.username,
        "password_configured": !auth.password.is_empty(),
        "token_configured": !auth.token.is_empty(),
        "ipc_prefix": ipc_prefix,
        "lightweight": lightweight,
        "auto_interval_mins": auto_mins,
        "allow_private_lan": allow_private_lan,
        "free_disk_mb": free_disk_mb,
        "last_at": last_at,
        "last_summary": last_summary,
        "job": current_remote_sync_snapshot()
    }))
}

/// GET `/api/patents/remote-sync/progress` — 查询远端多网盘同步后台进度
pub async fn api_get_patent_remote_sync_progress() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "job": current_remote_sync_snapshot()
    }))
}

/// POST `/api/patents/remote-sync/cancel` — 优雅取消正在进行的远端同步（保留已完成断点）
pub async fn api_cancel_patent_remote_sync() -> Json<Value> {
    let snap = {
        let guard = remote_sync_manager()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        guard.cancel_flag.store(true, Ordering::Relaxed);
        guard.snapshot.clone()
    };
    Json(json!({
        "status": "ok",
        "cancelling": snap.state == "running",
        "job": snap
    }))
}

/// POST `/api/patents/remote-sync` — 保存远端源配置、测试连通性（`action="test"`）或启动后台增量同步（`action="sync"`）
pub async fn api_patent_remote_sync(
    State(s): State<AppState>,
    Json(req): Json<RemoteSyncRequest>,
) -> Json<Value> {
    let mode = normalize_remote_mode(&req.mode).to_string();
    let db_cfg = s.db.clone();
    let stored = tokio::task::spawn_blocking(move || {
        db_cfg
            .get_settings_subset(&[
                SETTING_REMOTE_ALLOW_PRIVATE_LAN,
                SETTING_REMOTE_PASSWORD,
                SETTING_REMOTE_TOKEN,
                SETTING_REMOTE_AUTO_MINS,
            ])
            .unwrap_or_default()
    })
    .await
    .unwrap_or_default();
    let stored_allow_private_lan = stored
        .get(SETTING_REMOTE_ALLOW_PRIVATE_LAN)
        .is_some_and(|v| v.trim() == "1" || v.trim().eq_ignore_ascii_case("true"));
    let effective_allow_private_lan = req.allow_private_lan.unwrap_or(stored_allow_private_lan);
    let url = match validate_remote_url(&req.url, effective_allow_private_lan) {
        Ok(u) => u,
        Err(msg) => return Json(json!({ "status": "error", "message": msg })),
    };
    let validated_ipc = match validate_ipc_prefix_filter(&req.ipc_prefix) {
        Ok(v) => v,
        Err(msg) => return Json(json!({ "status": "error", "message": msg })),
    };
    let existing_password = stored
        .get(SETTING_REMOTE_PASSWORD)
        .cloned()
        .unwrap_or_default();
    let existing_token = stored
        .get(SETTING_REMOTE_TOKEN)
        .cloned()
        .unwrap_or_default();
    let effective_password = if req.clear_password {
        String::new()
    } else if let Some(p) = req.password.as_deref().filter(|p| !p.is_empty()) {
        p.to_string()
    } else {
        existing_password
    };
    let effective_token = if req.clear_token {
        String::new()
    } else if let Some(t) = req.token.as_deref().filter(|t| !t.is_empty()) {
        t.trim().to_string()
    } else {
        existing_token
    };
    let effective_auto_mins = if let Some(raw_mins) = req.auto_interval_mins {
        normalize_auto_interval_mins(raw_mins)
    } else {
        stored
            .get(SETTING_REMOTE_AUTO_MINS)
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map(normalize_auto_interval_mins)
            .unwrap_or(0)
    };

    let lw_str = if req.lightweight { "1" } else { "0" };
    let auto_str = effective_auto_mins.to_string();
    let allow_private_lan_str = if effective_allow_private_lan {
        "1"
    } else {
        "0"
    };
    let username_trimmed = req.username.trim().to_string();
    if let Err(e) = s.db.set_settings_batch(&[
        (SETTING_REMOTE_MODE, &mode),
        (SETTING_REMOTE_URL, &url),
        (SETTING_REMOTE_USERNAME, &username_trimmed),
        (SETTING_REMOTE_PASSWORD, &effective_password),
        (SETTING_REMOTE_TOKEN, &effective_token),
        (SETTING_REMOTE_IPC_PREFIX, &validated_ipc),
        (SETTING_REMOTE_LIGHTWEIGHT, lw_str),
        (SETTING_REMOTE_AUTO_MINS, &auto_str),
        (SETTING_REMOTE_ALLOW_PRIVATE_LAN, allow_private_lan_str),
    ]) {
        return Json(json!({
            "status": "error",
            "message": format!("保存远端订阅配置失败: {e}")
        }));
    }

    let action = req.action.trim().to_ascii_lowercase();
    if action == "save" || url.is_empty() {
        return Json(json!({
            "status": "ok",
            "saved": true,
            "mode": mode,
            "url": url,
            "password_configured": !effective_password.is_empty(),
            "token_configured": !effective_token.is_empty(),
            "auto_interval_mins": effective_auto_mins,
            "allow_private_lan": effective_allow_private_lan,
        }));
    }

    let auth = RemoteAuth {
        username: username_trimmed,
        password: effective_password,
        token: effective_token,
    };

    if action == "test" {
        let client = match build_remote_http_client(false) {
            Ok(c) => c,
            Err(msg) => return Json(json!({ "status": "error", "message": msg })),
        };
        return match discover_remote_files(
            &client,
            &mode,
            &url,
            &auth,
            effective_allow_private_lan,
            false,
        )
        .await
        {
            Ok((files, deduped_pairs)) => {
                let prev_manifest_raw =
                    s.db.get_setting(SETTING_REMOTE_MANIFEST)
                        .ok()
                        .flatten()
                        .unwrap_or_default();
                let manifest: HashMap<String, String> =
                    serde_json::from_str(&prev_manifest_raw).unwrap_or_default();
                let pending = files
                    .iter()
                    .filter(|f| {
                        let key = format!(
                            "{}|{}|{}|{}",
                            url, f.rel_path, validated_ipc, req.lightweight
                        );
                        !manifest.get(&key).is_some_and(|old| old == &f.sig)
                    })
                    .count();
                let total_mb: f64 =
                    files.iter().filter_map(|f| f.size).sum::<u64>() as f64 / (1024.0 * 1024.0);
                let sample_files: Vec<String> =
                    files.iter().take(5).map(|f| f.rel_path.clone()).collect();
                Json(json!({
                    "status": "ok",
                    "reachable": true,
                    "mode": mode,
                    "allow_private_lan": effective_allow_private_lan,
                    "detected_files": files.len(),
                    "pending_files": pending,
                    "deduped_pair_files": deduped_pairs,
                    "total_size_mb": (total_mb * 10.0).round() / 10.0,
                    "sample_files": sample_files,
                    "message": format!(
                        "连通成功！发现 {} 个可同步文件（新增/待同步 {} 个，自动去重 {} 个，约 {:.1} MB）",
                        files.len(),
                        pending,
                        deduped_pairs,
                        total_mb
                    )
                }))
            }
            Err(err) => Json(json!({
                "status": "error",
                "reachable": false,
                "message": err
            })),
        };
    }

    if let Some(free_mb) = free_disk_mb_for_db(&s.db) {
        if free_mb < MIN_FREE_DISK_MB {
            return Json(json!({
                "status": "error",
                "message": format!(
                    "本地磁盘剩余空间仅 {free_mb} MB（低于 {MIN_FREE_DISK_MB} MB 安全红线），已暂停远端拉取以保护硬盘"
                )
            }));
        }
    }

    let cancel_flag = {
        let mut guard = remote_sync_manager()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if guard.snapshot.state == "running" {
            return Json(json!({
                "status": "ok",
                "already_running": true,
                "job": guard.snapshot.clone()
            }));
        }
        let new_cancel = Arc::new(AtomicBool::new(false));
        guard.cancel_flag = new_cancel.clone();
        guard.snapshot = RemoteSyncJobSnapshot {
            state: "running".to_string(),
            mode: mode.clone(),
            url: url.clone(),
            free_disk_mb: free_disk_mb_for_db(&s.db),
            ..Default::default()
        };
        new_cancel
    };

    let db = s.db.clone();
    let mode_bg = mode.clone();
    let url_bg = url.clone();
    let force = req.force;
    let lightweight = req.lightweight;
    tokio::spawn(async move {
        if let Err(err) = execute_remote_sync_worker(
            db,
            mode_bg,
            url_bg,
            auth,
            validated_ipc,
            lightweight,
            force,
            cancel_flag,
            false,
            true,
            effective_allow_private_lan,
        )
        .await
        {
            update_remote_sync_snapshot(|snap| {
                snap.state = "error".to_string();
                snap.current_file.clear();
                snap.errors.push(err.clone());
                snap.summary = format!("远端同步失败: {err}");
            });
        }
    });

    Json(json!({
        "status": "ok",
        "started": true,
        "mode": mode,
        "url": url,
        "job": current_remote_sync_snapshot()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use axum::http::{HeaderMap, StatusCode};
    use axum::response::IntoResponse;
    use axum::routing::{any, get};
    use axum::Router;
    use std::io::Write;

    #[test]
    fn webdav_multistatus_parser_handles_mixed_namespaces_and_filters_work_dirs() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
        <D:multistatus xmlns:D="DAV:">
          <D:response>
            <D:href>/dav/patents/</D:href>
            <D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop></D:propstat>
          </D:response>
          <D:response>
            <D:href>/dav/patents/2026Q3/</D:href>
            <D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop></D:propstat>
          </D:response>
          <D:response>
            <D:href>/dav/patents/BIBS-10-A_20260728.jsonl.gz</D:href>
            <D:propstat><D:prop>
              <D:resourcetype/>
              <D:getcontentlength>4096</D:getcontentlength>
              <D:getetag>"abc-123"</D:getetag>
              <D:getlastmodified>Fri, 28 Nov 2026 01:00:00 GMT</D:getlastmodified>
            </D:prop></D:propstat>
          </D:response>
        </D:multistatus>"#;

        let parsed = parse_webdav_multistatus_xml(xml);
        assert_eq!(parsed.len(), 3);
        assert!(parsed[0].is_dir);
        assert!(parsed[1].is_dir);
        assert!(!parsed[2].is_dir);
        assert_eq!(parsed[2].size, Some(4096));
        assert_eq!(parsed[2].etag, "abc-123");
    }

    #[tokio::test]
    async fn webdav_hrefs_outside_root_prefix_cross_host_or_dotdot_are_skipped() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
        <D:multistatus xmlns:D="DAV:">
          <D:response><D:href>/dav/patents/2026Q3/ok_batch.jsonl</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>10</D:getcontentlength><D:getetag>"e1"</D:getetag></D:prop></D:propstat></D:response>
          <D:response><D:href>/dav/patents-secret/leak.jsonl</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>10</D:getcontentlength></D:prop></D:propstat></D:response>
          <D:response><D:href>/etc/passwd</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>10</D:getcontentlength></D:prop></D:propstat></D:response>
          <D:response><D:href>http://evil.example.net/dav/patents/other_host.jsonl</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>10</D:getcontentlength></D:prop></D:propstat></D:response>
          <D:response><D:href>/dav/patents/..%2F..%2Fsecret.jsonl</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>10</D:getcontentlength></D:prop></D:propstat></D:response>
          <D:response><D:href>../other/secret.pdf</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>10</D:getcontentlength></D:prop></D:propstat></D:response>
          <D:response><D:href>/dav/patents/..\secret_bs.jsonl</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>10</D:getcontentlength></D:prop></D:propstat></D:response>
          <D:response><D:href>/dav/patents/..%5Csecret_enc.jsonl</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>10</D:getcontentlength></D:prop></D:propstat></D:response>
          <D:response><D:href>/dav/patents/..%5csecret_enc_lower.jsonl</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>10</D:getcontentlength></D:prop></D:propstat></D:response>
        </D:multistatus>"#;
        let xml_body = xml.to_string();
        let app = Router::new().fallback(move || {
            let body = xml_body.clone();
            async move { (StatusCode::MULTI_STATUS, body).into_response() }
        });
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let srv = tokio::spawn(async move {
            let _ = axum::Server::from_tcp(listener)
                .expect("tcp")
                .serve(app.into_make_service())
                .await;
        });
        let client = build_remote_http_client(true).expect("client");
        let auth = RemoteAuth {
            username: String::new(),
            password: String::new(),
            token: String::new(),
        };
        let (files, _) = discover_remote_files(
            &client,
            "webdav",
            &format!("http://{addr}/dav/patents"),
            &auth,
            true,
            true,
        )
        .await
        .expect("discover webdav");
        let paths: Vec<&str> = files.iter().map(|f| f.rel_path.as_str()).collect();
        assert_eq!(
            paths,
            vec!["2026Q3/ok_batch.jsonl"],
            "越界/跨主机/编码穿越 href 必须被跳过: {paths:?}"
        );
        srv.abort();
    }

    #[test]
    fn manifest_parser_dedups_jsonl_gz_over_csv_and_skips_work_temp_paths() {
        let base =
            reqwest::Url::parse("https://r2.example.com/patents/innoforge-feed.json").expect("url");
        let manifest = json!({
            "version": 1,
            "files": [
                {"path": "work_v2/10-A/20260728.zip", "size": 9999},
                {"path": "STATUS_v2.json", "size": 500},
                {"path": "2026Q3/BIBS-10-A_20260728.csv", "size": 2000, "sha256": "aaa"},
                {"path": "2026Q3/BIBS-10-A_20260728.jsonl", "size": 1800, "sha256": "bbb"},
                {"path": "2026Q3/BIBS-10-A_20260728.jsonl.gz", "size": 450, "sha256": "ccc"}
            ]
        });
        let (files, deduped) = parse_remote_manifest_json(&base, &manifest, false).expect("parse");
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].rel_path, "2026Q3/BIBS-10-A_20260728.jsonl.gz");
        assert_eq!(
            files[0].download_url,
            "https://r2.example.com/patents/2026Q3/BIBS-10-A_20260728.jsonl.gz"
        );
        assert_eq!(deduped, 2);
    }

    #[tokio::test]
    async fn webdav_302_redirect_and_manifest_sync_import_gz_and_skip_unchanged() {
        // 准备真实的 .jsonl.gz 数据（模拟天翼云 CDN 302 直链或 R2/OSS 托管文件）
        let mut gz_buf = Vec::new();
        {
            let mut enc =
                flate2::write::GzEncoder::new(&mut gz_buf, flate2::Compression::default());
            enc.write_all(
                concat!(
                    "{\"patent_number\":\"CN990901A\",\"title\":\"高压氧舱调压控制方法\",\"ipc_codes\":\"A61G10/02\"}\n",
                    "{\"patent_number\":\"CN990902A\",\"title\":\"通用手机外壳结构\",\"ipc_codes\":\"H04M1/02\"}\n"
                )
                .as_bytes(),
            )
            .expect("write gz");
            enc.finish().expect("finish gz");
        }
        let gz_sha256 = format!("{:x}", Sha256::digest(&gz_buf));
        let gz_bytes = Arc::new(gz_buf);

        // 启动第二个端口模拟「第三方 CDN 主机」，断言跨主机 302 重定向绝不携带 WebDAV Authorization 头！
        let cdn_seen_auth = Arc::new(AtomicBool::new(false));
        let cdn_auth_flag = cdn_seen_auth.clone();
        let cdn_bytes = gz_bytes.clone();
        let feed_sha256 = gz_sha256.clone();
        let cdn_app = Router::new().route(
            "/cdn/2026Q3/batch.jsonl.gz",
            get(move |headers: HeaderMap| {
                let flag = cdn_auth_flag.clone();
                let data = cdn_bytes.clone();
                async move {
                    if headers.contains_key(axum::http::header::AUTHORIZATION) {
                        flag.store(true, Ordering::Relaxed);
                    }
                    (StatusCode::OK, data.as_ref().clone())
                }
            }),
        );
        let cdn_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("cdn bind");
        let cdn_addr = cdn_listener.local_addr().expect("cdn addr");
        let cdn_srv = tokio::spawn(async move {
            let _ = axum::Server::from_tcp(cdn_listener)
                .expect("cdn tcp")
                .serve(cdn_app.into_make_service())
                .await;
        });

        // 启动第一个端口模拟 OpenList WebDAV + Manifest 静态服务
        let cdn_redirect_url = format!("http://{cdn_addr}/cdn/2026Q3/batch.jsonl.gz");
        let dav_size = gz_bytes.len();
        let redir_for_dav = cdn_redirect_url.clone();
        let dav_app = Router::new()
            .route(
                "/dav/patents/",
                any(move |headers: HeaderMap| async move {
                    let has_auth = headers
                        .get(axum::http::header::AUTHORIZATION)
                        .and_then(|v| v.to_str().ok())
                        .is_some_and(|v| v.starts_with("Basic "));
                    if !has_auth {
                        return (StatusCode::UNAUTHORIZED, "need auth".to_string()).into_response();
                    }
                    let xml = format!(
                        r#"<?xml version="1.0" encoding="utf-8"?>
                        <d:multistatus xmlns:d="DAV:">
                          <d:response><d:href>/dav/patents/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop></d:propstat></d:response>
                          <d:response><d:href>/dav/patents/batch.jsonl.gz</d:href><d:propstat><d:prop><d:resourcetype/><d:getcontentlength>{dav_size}</d:getcontentlength><d:getetag>"v1"</d:getetag></d:prop></d:propstat></d:response>
                        </d:multistatus>"#
                    );
                    (StatusCode::MULTI_STATUS, xml).into_response()
                }),
            )
            .route(
                "/dav/patents/batch.jsonl.gz",
                get(move || {
                    let target = redir_for_dav.clone();
                    async move {
                        (
                            StatusCode::FOUND,
                            [(axum::http::header::LOCATION, target)],
                        )
                    }
                }),
            )
            .route(
                "/feed/innoforge-feed.json",
                get(move || {
                    let target = cdn_redirect_url.clone();
                    async move {
                        Json(json!({
                            "version": 1,
                            "files": [{
                                "path": "2026Q3/batch.jsonl.gz",
                                "url": target,
                                "size": dav_size,
                                "sha256": feed_sha256
                            }]
                        }))
                    }
                }),
            );
        let dav_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("dav bind");
        let dav_addr = dav_listener.local_addr().expect("dav addr");
        let dav_srv = tokio::spawn(async move {
            let _ = axum::Server::from_tcp(dav_listener)
                .expect("dav tcp")
                .serve(dav_app.into_make_service())
                .await;
        });

        let db = Arc::new(Database::init(":memory:").expect("init db"));
        let auth = RemoteAuth {
            username: "reader".to_string(),
            password: "readonly-secret".to_string(),
            token: String::new(),
        };
        let cancel = Arc::new(AtomicBool::new(false));

        // 1) WebDAV 首次同步（含跨主机 302 跳转 + A61 IPC 过滤）
        let first = execute_remote_sync_worker(
            db.clone(),
            "webdav".to_string(),
            format!("http://{dav_addr}/dav/patents"),
            auth.clone(),
            "A61".to_string(),
            true,
            false,
            cancel.clone(),
            true,
            false,
            true,
        )
        .await
        .expect("webdav sync 1");
        assert_eq!(first["imported_patents"], 1);
        assert_eq!(first["filtered_out"], 1);
        assert!(
            !cdn_seen_auth.load(Ordering::Relaxed),
            "跨主机 302 重定向严禁将 WebDAV Authorization 凭证泄露给第三方 CDN"
        );

        // 2) 再次 WebDAV 同步应直接跳过未变更文件
        let second = execute_remote_sync_worker(
            db.clone(),
            "webdav".to_string(),
            format!("http://{dav_addr}/dav/patents"),
            auth,
            "A61".to_string(),
            true,
            false,
            cancel.clone(),
            true,
            false,
            true,
        )
        .await
        .expect("webdav sync 2");
        assert_eq!(second["imported_patents"], 0);
        assert_eq!(second["skipped_unchanged_files"], 1);

        // 3) Manifest 清单模式同样可直接拉取 R2/OSS 风格直链
        let manifest_res = execute_remote_sync_worker(
            db.clone(),
            "manifest".to_string(),
            format!("http://{dav_addr}/feed"),
            RemoteAuth {
                username: String::new(),
                password: String::new(),
                token: String::new(),
            },
            String::new(),
            true,
            false,
            cancel,
            true,
            false,
            true,
        )
        .await
        .expect("manifest sync");
        assert_eq!(manifest_res["imported_patents"], 2);

        dav_srv.abort();
        cdn_srv.abort();
    }

    #[test]
    fn parse_remote_manifest_dedups_over_500_sibling_pairs_without_truncating() {
        const { assert!(MAX_REMOTE_FILES >= 4000) };
        const { assert!(MAX_REMOTE_RAW_FILES >= MAX_REMOTE_FILES * 4) };

        let mut files = Vec::new();
        for i in 0..300 {
            let stem = format!("2026Q4/BIBS-10-A_{i:04}");
            files.push(json!({ "path": format!("{stem}.csv"), "size": 100, "sha256": "aaa" }));
            files.push(json!({ "path": format!("{stem}.jsonl"), "size": 200, "sha256": "bbb" }));
        }
        let manifest_url =
            reqwest::Url::parse("https://feed.example.test/innoforge-feed.json").expect("url");
        let (deduped, deduped_pairs) =
            parse_remote_manifest_json(&manifest_url, &json!({ "files": files }), false)
                .expect("parse manifest");
        assert_eq!(deduped.len(), 300, "600 个成对条目不应在 500 处被提前截断");
        assert_eq!(deduped_pairs, 300);
        assert!(deduped.iter().all(|e| e.rel_path.ends_with(".jsonl")));
    }

    #[test]
    fn ssrf_guards_reject_private_metadata_userinfo_and_downgrade_inputs() {
        for bad in [
            "http://127.0.0.1:8080/dav",
            "http://localhost/patents",
            "http://localhost./patents",
            "http://169.254.169.254/latest/meta-data",
            "http://10.0.0.8/x",
            "http://192.168.1.10/x",
            "http://[::1]/x",
            "http://2130706433/x",
            "https://user:pass@example.com/dav",
        ] {
            assert!(
                validate_remote_url(bad, false).is_err(),
                "默认模式应拒绝 {bad}"
            );
        }
        assert!(validate_remote_url("https://example.com/dav/patents", false).is_ok());
        assert!(ip_is_forbidden("169.254.169.254".parse().unwrap()));
        assert!(ip_is_forbidden("::ffff:127.0.0.1".parse().unwrap()));
        assert!(!ip_is_forbidden("8.8.8.8".parse().unwrap()));

        // 显式允许局域网后：本机 OpenList / 局域网 NAS 可用
        for ok_lan in [
            "http://127.0.0.1:5244/dav",
            "http://localhost:5244/dav",
            "http://192.168.1.10:5005/dav",
            "http://[::1]:5244/dav",
        ] {
            assert!(
                validate_remote_url(ok_lan, true).is_ok(),
                "allow_private_lan 应放行局域网地址 {ok_lan}"
            );
        }
        // 但无论 allow_private_lan 是否开启，云元数据地址永远硬禁止（含末尾点 FQDN 变体）
        for meta in [
            "http://169.254.169.254/latest/meta-data",
            "http://169.254.10.20/x",
            "http://metadata.google.internal/computeMetadata/v1/",
            "http://metadata.google.internal./computeMetadata/v1/",
            "http://METADATA.GOOGLE.INTERNAL./x",
            "http://2852039166/x",
            "http://0xa9fea9fe/x",
            "http://[fe80::1]/x",
            "http://[fe80:ec2::254]/x",
            "http://[fd00:ec2::254]/x",
        ] {
            for allow in [false, true] {
                let err = validate_remote_url(meta, allow)
                    .expect_err(&format!("云元数据地址必须永远拒绝: {meta} (allow={allow})"));
                assert!(
                    err.contains("元数据") || err.contains("禁止"),
                    "拒绝理由应明确: {err}"
                );
            }
        }

        // 清单内显式指向内网/本机的 URL 在解析阶段直接跳过（默认模式）
        let base = reqwest::Url::parse("https://feed.example.com/innoforge-feed.json").unwrap();
        let manifest = json!({
            "files": [
                {"path": "good.jsonl", "url": "https://cdn.example.com/good.jsonl", "size": 10},
                {"path": "evil1.jsonl", "url": "http://127.0.0.1/evil1.jsonl", "size": 10},
                {"path": "evil2.jsonl", "url": "http://169.254.169.254/evil2.jsonl", "size": 10},
                {"path": "evil3.jsonl", "url": "https://u:p@cdn.example.com/evil3.jsonl", "size": 10}
            ]
        });
        let (files, _) = parse_remote_manifest_json(&base, &manifest, false).expect("parse");
        let paths: Vec<&str> = files.iter().map(|f| f.rel_path.as_str()).collect();
        assert_eq!(
            paths,
            vec!["good.jsonl"],
            "清单内网/元数据/带凭据直链必须被过滤: {paths:?}"
        );

        // allow_private_lan=true 时局域网直链放行，但云元数据直链仍必须被过滤
        let manifest_lan = json!({
            "files": [
                {"path": "lan_ok.jsonl", "url": "http://192.168.1.20:5244/lan_ok.jsonl", "size": 10},
                {"path": "meta_google.jsonl", "url": "http://metadata.google.internal./x.jsonl", "size": 10},
                {"path": "meta_aws.jsonl", "url": "http://169.254.169.254/x.jsonl", "size": 10},
                {"path": "meta_aws_v6.jsonl", "url": "http://[fd00:ec2::254]/x.jsonl", "size": 10},
                {"path": "meta_fe80.jsonl", "url": "http://[fe80::1]/x.jsonl", "size": 10}
            ]
        });
        let (files_lan, _) = parse_remote_manifest_json(&base, &manifest_lan, true).expect("parse");
        let paths_lan: Vec<&str> = files_lan.iter().map(|f| f.rel_path.as_str()).collect();
        assert_eq!(
            paths_lan,
            vec!["lan_ok.jsonl"],
            "开启局域网后仍必须过滤云元数据直链: {paths_lan:?}"
        );
    }

    #[test]
    fn redirect_target_rejects_downgrade_same_port_and_backslash_escape() {
        let cur = reqwest::Url::parse("https://nas.example.com:8443/dav/patents/").unwrap();
        let downgrade =
            reqwest::Url::parse("http://nas.example.com:8443/dav/patents/a.jsonl").unwrap();
        let err = validate_redirect_target(&cur, &downgrade)
            .expect_err("同端口 https->http 降级必须拒绝");
        assert!(err.contains("降级"), "错误应说明降级: {err}");
        let other_downgrade = reqwest::Url::parse("http://cdn.example.com/a").unwrap();
        assert!(validate_redirect_target(&cur, &other_downgrade).is_err());

        let bs = reqwest::Url::parse("https://nas.example.com:8443/dav/secret%5c..%5cx").unwrap();
        let err_bs = validate_redirect_target(&cur, &bs).expect_err("反斜杠逃逸必须拒绝");
        assert!(err_bs.contains("反斜杠"), "错误应说明反斜杠: {err_bs}");

        let userinfo = reqwest::Url::parse("https://u:p@nas.example.com/x").unwrap();
        assert!(validate_redirect_target(&cur, &userinfo).is_err());

        let same = reqwest::Url::parse("https://nas.example.com:8443/dav/patents/a.jsonl").unwrap();
        assert!(validate_redirect_target(&cur, &same).is_ok());
    }

    #[tokio::test]
    async fn allow_private_lan_persists_and_blocks_cloud_metadata_over_dns_route() {
        let db = Database::init(":memory:").expect("init db");
        assert!(!load_remote_config_from_db(&db).8, "默认必须为 false");
        db.set_setting(SETTING_REMOTE_ALLOW_PRIVATE_LAN, "1")
            .expect("save");
        assert!(
            load_remote_config_from_db(&db).8,
            "持久化后重新加载必须为 true"
        );

        let req: RemoteSyncRequest = serde_json::from_value(json!({
            "mode": "webdav",
            "url": "http://127.0.0.1:5244/dav",
            "action": "save"
        }))
        .expect("deserialize");
        assert_eq!(req.allow_private_lan, None, "省略时沿用已存配置");

        let client = build_remote_http_client(true).expect("client");
        let auth = RemoteAuth {
            username: String::new(),
            password: String::new(),
            token: String::new(),
        };
        // 即使 allow_private=true，云元数据地址也必须在任何网络请求前被硬拒绝
        for meta in [
            "http://169.254.169.254/latest/meta-data",
            "http://metadata.google.internal./computeMetadata/v1/",
            "http://[fd00:ec2::254]/latest/meta-data",
            "http://[fe80::1]/x",
        ] {
            let err = send_with_safe_redirects(
                &client,
                reqwest::Method::GET,
                meta,
                &auth,
                &[],
                None,
                true,
                true,
            )
            .await
            .expect_err(&format!("allow_private=true 也必须硬禁止元数据地址 {meta}"));
            assert!(err.contains("元数据"), "错误应明确指出云元数据硬禁: {err}");
        }
    }

    #[tokio::test]
    async fn manifest_error_redacts_candidate_query_secret() {
        let app = Router::new()
            .fallback(|| async { (StatusCode::INTERNAL_SERVER_ERROR, "boom").into_response() });
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let srv = tokio::spawn(async move {
            let _ = axum::Server::from_tcp(listener)
                .expect("tcp")
                .serve(app.into_make_service())
                .await;
        });
        let client = build_remote_http_client(true).expect("client");
        let auth = RemoteAuth {
            username: String::new(),
            password: String::new(),
            token: String::new(),
        };
        let err = discover_manifest_files(
            &client,
            &format!("http://{addr}/feed?token=SUPER_SECRET_QUERY"),
            &auth,
            true,
            true,
        )
        .await
        .expect_err("500 should fail discovery");
        assert!(
            !err.contains("SUPER_SECRET_QUERY"),
            "manifest 错误消息绝不能泄露查询参数: {err}"
        );
        assert!(err.contains("/feed"), "应保留脱敏后的路径: {err}");
        srv.abort();
    }

    #[tokio::test]
    async fn stream_download_rejects_sha256_mismatch() {
        let payload = b"tampered content".to_vec();
        let data = payload.clone();
        let app = Router::new().route(
            "/file.jsonl.gz",
            get(move || {
                let d = data.clone();
                async move { (StatusCode::OK, d) }
            }),
        );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let srv = tokio::spawn(async move {
            let _ = axum::Server::from_tcp(listener)
                .expect("tcp")
                .serve(app.into_make_service())
                .await;
        });
        let client = build_remote_http_client(true).expect("client");
        let auth = RemoteAuth {
            username: String::new(),
            password: String::new(),
            token: String::new(),
        };
        let cancel = AtomicBool::new(false);
        let err = stream_download_to_temp(
            &client,
            &format!("http://{addr}/file.jsonl.gz"),
            "file.jsonl.gz",
            &auth,
            &cancel,
            Some("0000000000000000000000000000000000000000000000000000000000000000"),
            true,
            true,
            |_| {},
        )
        .await
        .expect_err("sha256 mismatch must fail");
        assert!(err.contains("sha256 校验失败"), "错误应明确: {err}");
        srv.abort();
    }

    #[tokio::test]
    async fn default_mode_rejects_loopback_request_without_allow_private() {
        let client = build_remote_http_client(true).expect("client");
        let auth = RemoteAuth {
            username: String::new(),
            password: String::new(),
            token: String::new(),
        };
        // 即使端口无人监听，也应在发请求前被 DNS/IP 校验拦截
        let err = send_with_safe_redirects(
            &client,
            reqwest::Method::GET,
            "http://127.0.0.1:9/dav/patents",
            &auth,
            &[],
            None,
            false,
            false,
        )
        .await
        .expect_err("默认模式必须拦截本机回环地址");
        assert!(
            err.contains("禁止访问") || err.contains("拒绝"),
            "错误应明确: {err}"
        );
    }

    #[tokio::test]
    async fn pinned_client_resolves_host_to_prevalidated_socket_addrs() {
        // 证明 resolve_to_addrs 把 host 钉死在已校验地址上：假域名本身不可解析，只有钉住 127.0.0.1 才连得上
        let std_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = std_listener.local_addr().expect("addr");
        let app = Router::new().route("/ping", get(|| async { "pong" }));
        let srv = tokio::spawn(async move {
            let _ = axum::Server::from_tcp(std_listener)
                .expect("tcp")
                .serve(app.into_make_service())
                .await;
        });
        let client =
            build_pinned_remote_http_client(true, "pinned.invalid", std::slice::from_ref(&addr))
                .expect("client");
        let resp = client
            .get(format!("http://pinned.invalid:{}/ping", addr.port()))
            .send()
            .await
            .expect("send to pinned addr");
        assert_eq!(resp.status().as_u16(), 200);
        assert_eq!(resp.text().await.expect("text"), "pong");
        srv.abort();
    }

    #[tokio::test]
    async fn truncated_gz_file_fails_sync_and_is_not_recorded_in_manifest() {
        // 截断的 .jsonl.gz：sha256 与清单一致（模拟远端文件本身损坏/传输截断），
        // 下载校验通过但解压入库必须报错，且绝不能把该文件写入 manifest 跳过后续重试。
        let full_gz = {
            let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            for i in 0..200 {
                enc.write_all(
                    format!(
                        "{{\"patent_number\":\"CN991{i:03}A\",\"title\":\"固态电池测试专利 {i}\"}}\n"
                    )
                    .as_bytes(),
                )
                .expect("write gz payload");
            }
            enc.finish().expect("finish gz")
        };
        let cut = full_gz.len() * 2 / 3;
        let truncated = full_gz.get(..cut).expect("prefix").to_vec();
        let truncated_sha = format!("{:x}", Sha256::digest(&truncated));
        let trunc_size = truncated.len();

        let bytes_for_route = Arc::new(truncated);
        let file_bytes = bytes_for_route.clone();
        let app = Router::new()
            .route(
                "/feed/innoforge-feed.json",
                get(move || async move {
                    Json(json!({
                        "version": 1,
                        "files": [{
                            "path": "2026Q3/truncated.jsonl.gz",
                            "size": trunc_size,
                            "sha256": truncated_sha.clone()
                        }]
                    }))
                }),
            )
            .route(
                "/feed/2026Q3/truncated.jsonl.gz",
                get(move || {
                    let data = file_bytes.clone();
                    async move { (StatusCode::OK, data.as_ref().clone()) }
                }),
            );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let srv = tokio::spawn(async move {
            let _ = axum::Server::from_tcp(listener)
                .expect("tcp")
                .serve(app.into_make_service())
                .await;
        });

        let db = Arc::new(Database::init(":memory:").expect("init db"));
        let auth = RemoteAuth {
            username: String::new(),
            password: String::new(),
            token: String::new(),
        };
        for round in 1..=2 {
            let cancel = Arc::new(AtomicBool::new(false));
            let res = execute_remote_sync_worker(
                db.clone(),
                "manifest".to_string(),
                format!("http://{addr}/feed"),
                auth.clone(),
                String::new(),
                true,
                false,
                cancel,
                true,
                false,
                true,
            )
            .await
            .expect("worker should complete with per-file errors");
            assert_eq!(res["imported_patents"], 0, "第 {round} 轮不得导入截断文件");
            let errors = res["errors"].as_array().expect("errors array");
            assert!(
                !errors.is_empty(),
                "第 {round} 轮截断 .jsonl.gz 必须产生明确错误而不是静默成功"
            );
            assert_eq!(
                res["skipped_unchanged_files"], 0,
                "第 {round} 轮失败文件不得被记入 manifest 而在后续轮次被跳过"
            );
        }
        let manifest_raw = db
            .get_setting(SETTING_REMOTE_MANIFEST)
            .ok()
            .flatten()
            .unwrap_or_default();
        assert!(
            !manifest_raw.contains("truncated.jsonl.gz"),
            "失败文件绝不能写入 manifest: {manifest_raw}"
        );
        srv.abort();
    }

    #[test]
    fn redact_url_strips_query_and_userinfo() {
        let u = reqwest::Url::parse(
            "https://cdn.example.com/a/b.jsonl.gz?X-Amz-Signature=supersecret#frag",
        )
        .unwrap();
        let red = redact_url(&u);
        assert_eq!(red, "https://cdn.example.com/a/b.jsonl.gz");
        assert!(!red.contains("supersecret"));
    }
}
