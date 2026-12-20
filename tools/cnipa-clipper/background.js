"use strict";

const DEFAULT_CONFIG = {
  serverUrl: "http://127.0.0.1:3000",
  accessToken: "",
  defaultTag: "国知局收录"
};

function normalizeServerUrl(raw) {
  const trimmed = String(raw || "").trim();
  if (!trimmed) return DEFAULT_CONFIG.serverUrl;
  let parsed;
  try {
    parsed = new URL(trimmed);
  } catch (_err) {
    throw new Error("服务地址必须以 http:// 或 https:// 开头");
  }
  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    throw new Error("服务地址必须以 http:// 或 https:// 开头");
  }
  if (parsed.username || parsed.password) {
    throw new Error("服务地址不允许内嵌用户名或密码");
  }
  return parsed.origin;
}

function buildAuthHeaders(cfg) {
  const headers = { "Content-Type": "application/json" };
  const token = String(cfg.accessToken || "").trim();
  if (token) {
    headers["Authorization"] = `Bearer ${token}`;
    headers["X-InnoForge-Token"] = token;
  }
  return headers;
}

async function getConfig() {
  const stored = await chrome.storage.local.get(["serverUrl", "accessToken", "defaultTag"]);
  return {
    serverUrl: stored.serverUrl || DEFAULT_CONFIG.serverUrl,
    accessToken: stored.accessToken || "",
    defaultTag: stored.defaultTag || DEFAULT_CONFIG.defaultTag
  };
}

async function saveConfig(next) {
  const serverUrl = normalizeServerUrl(next.serverUrl);
  const accessToken = String(next.accessToken || "").trim();
  const defaultTag = String(next.defaultTag || DEFAULT_CONFIG.defaultTag).trim() || DEFAULT_CONFIG.defaultTag;
  const saved = { serverUrl, accessToken, defaultTag };
  await chrome.storage.local.set(saved);
  return saved;
}

async function fetchWithTimeout(url, options, timeoutMs) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  try {
    return await fetch(url, { ...options, signal: controller.signal });
  } finally {
    clearTimeout(timer);
  }
}

async function testConnection(overrideCfg) {
  const baseCfg = await getConfig();
  const cfg = overrideCfg
    ? {
        serverUrl: normalizeServerUrl(
          overrideCfg.serverUrl !== undefined ? overrideCfg.serverUrl : baseCfg.serverUrl
        ),
        accessToken: String(
          overrideCfg.accessToken !== undefined ? overrideCfg.accessToken : baseCfg.accessToken
        ).trim(),
        defaultTag: String(
          overrideCfg.defaultTag !== undefined ? overrideCfg.defaultTag : baseCfg.defaultTag
        ).trim() || DEFAULT_CONFIG.defaultTag
      }
    : { ...baseCfg, serverUrl: normalizeServerUrl(baseCfg.serverUrl) };
  const url = `${cfg.serverUrl}/api/version`;
  try {
    const resp = await fetchWithTimeout(
      url,
      { method: "GET", headers: buildAuthHeaders(cfg) },
      8000
    );
    if (resp.status === 401) {
      return { ok: false, status: 401, message: "需要访问令牌（Token）或令牌不匹配" };
    }
    if (!resp.ok) {
      return { ok: false, status: resp.status, message: `服务返回 HTTP ${resp.status}` };
    }
    const data = await resp.json();
    return {
      ok: true,
      version: data.version || "",
      db_path: data.db_path || "",
      serverUrl: cfg.serverUrl
    };
  } catch (err) {
    return {
      ok: false,
      status: 0,
      message: err && err.name === "AbortError"
        ? "连接本机创研台超时（请确认服务已启动）"
        : `无法连接 ${cfg.serverUrl}：${err && err.message ? err.message : "网络错误"}`
    };
  }
}

async function clipPatents(payload) {
  const cfg = await getConfig();
  const serverUrl = normalizeServerUrl(cfg.serverUrl);
  const patents = Array.isArray(payload && payload.patents) ? payload.patents : [];
  if (patents.length === 0) {
    return { ok: false, status: 400, message: "当前页面未提取到专利数据" };
  }
  const tags = Array.isArray(payload && payload.tags) && payload.tags.length > 0
    ? payload.tags
    : (cfg.defaultTag ? [cfg.defaultTag] : []);

  try {
    const resp = await fetchWithTimeout(
      `${serverUrl}/api/patents/clip`,
      {
        method: "POST",
        headers: buildAuthHeaders(cfg),
        body: JSON.stringify({ patents, tags })
      },
      60000
    );
    if (resp.status === 401) {
      return { ok: false, status: 401, message: "认证失败（401），请点击扩展图标填写创研台访问令牌" };
    }
    const data = await resp.json();
    if (!resp.ok || data.status !== "ok") {
      return {
        ok: false,
        status: resp.status,
        message: data.message || `收录失败 (HTTP ${resp.status})`
      };
    }
    return {
      ok: true,
      imported: Number(data.imported || 0),
      chunks: Number(data.chunks || 0),
      skipped: Number(data.skipped || 0),
      saved: Array.isArray(data.saved) ? data.saved : [],
      message: data.message || "收录成功",
      serverUrl
    };
  } catch (err) {
    return {
      ok: false,
      status: 0,
      message: err && err.name === "AbortError"
        ? "发送本机创研台超时（若后台正在批量同步数据请稍后再试，或检查服务是否运行）"
        : `无法连接 ${serverUrl}：${err && err.message ? err.message : "网络错误"}`
    };
  }
}

function handleRuntimeMessage(msg, sender, sendResponse) {
  if (!msg || typeof msg !== "object") return false;
  // 配置读取/保存/测试连接仅允许扩展自身 popup 页面发起，阻断 content script / 网页侧越权 (#327)
  if (
    msg.type === "GET_CONFIG" ||
    msg.type === "SAVE_CONFIG" ||
    msg.type === "TEST_CONNECTION"
  ) {
    if (sender && sender.tab) {
      sendResponse({ ok: false, status: 403, message: "拒绝来自网页上下文的配置访问" });
      return false;
    }
  }
  if (msg.type === "GET_CONFIG") {
    getConfig().then((cfg) => sendResponse({ ok: true, config: cfg }))
      .catch((err) => sendResponse({ ok: false, message: err.message }));
    return true;
  }
  if (msg.type === "SAVE_CONFIG") {
    saveConfig(msg.config || {}).then((cfg) => sendResponse({ ok: true, config: cfg }))
      .catch((err) => sendResponse({ ok: false, message: err.message }));
    return true;
  }
  if (msg.type === "TEST_CONNECTION") {
    testConnection(msg.config || null).then(sendResponse)
      .catch((err) => sendResponse({ ok: false, message: err.message }));
    return true;
  }
  if (msg.type === "CLIP_PATENTS") {
    clipPatents(msg.payload || {}).then(sendResponse)
      .catch((err) => sendResponse({ ok: false, message: err.message }));
    return true;
  }
  return false;
}

if (typeof chrome !== "undefined" && chrome.runtime && chrome.runtime.onMessage) {
  chrome.runtime.onMessage.addListener(handleRuntimeMessage);
}

if (typeof module !== "undefined" && module.exports) {
  module.exports = {
    DEFAULT_CONFIG,
    normalizeServerUrl,
    testConnection,
    handleRuntimeMessage
  };
}
