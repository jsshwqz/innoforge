"use strict";

(function () {
  let detectedPatents = [];

  function setStatus(el, text, kind) {
    el.textContent = text || "";
    el.className = `status ${kind || ""}`.trim();
  }

  function renderPreview(patents, selectionMode) {
    const summaryEl = document.getElementById("detect-summary");
    const listEl = document.getElementById("preview-list");
    const btnClip = document.getElementById("btn-clip");
    listEl.textContent = "";

    if (!patents || patents.length === 0) {
      summaryEl.textContent = "当前标签页未检测到国知局/专利条目（请先打开国知局检索结果或详情页）。";
      btnClip.disabled = true;
      return;
    }

    const modeHint = selectionMode === "checked" ? "（仅已勾选条目）" : "";
    summaryEl.textContent = `已识别 ${patents.length} 件专利${modeHint}`;
    btnClip.disabled = false;

    for (const item of patents.slice(0, 12)) {
      const box = document.createElement("div");
      box.className = "preview-item";

      const top = document.createElement("div");
      top.className = "preview-top";
      const pn = document.createElement("span");
      pn.className = "pn";
      pn.textContent = item.patent_number || item.application_number || "(未知公开号)";
      top.appendChild(pn);

      if (item.legal_status) {
        const badge = document.createElement("span");
        badge.className = "badge";
        badge.textContent = item.legal_status;
        top.appendChild(badge);
      }

      const title = document.createElement("div");
      title.className = "item-title";
      title.textContent = item.title || "(无标题)";

      box.appendChild(top);
      box.appendChild(title);
      listEl.appendChild(box);
    }
    if (patents.length > 12) {
      const more = document.createElement("div");
      more.className = "muted";
      more.textContent = `…… 其余 ${patents.length - 12} 件将一并收录`;
      listEl.appendChild(more);
    }
  }

  function readFormConfig() {
    return {
      serverUrl: document.getElementById("cfg-server-url").value,
      accessToken: document.getElementById("cfg-token").value,
      defaultTag: document.getElementById("cfg-tag").value
    };
  }

  async function loadConfig() {
    chrome.runtime.sendMessage({ type: "GET_CONFIG" }, (res) => {
      if (res && res.ok && res.config) {
        document.getElementById("cfg-server-url").value = res.config.serverUrl || "http://127.0.0.1:3001";
        document.getElementById("cfg-token").value = res.config.accessToken || "";
        document.getElementById("cfg-tag").value = res.config.defaultTag || "国知局收录";
      }
    });
  }

  function scanActiveTab() {
    const summaryEl = document.getElementById("detect-summary");
    chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
      const tab = tabs && tabs[0];
      if (!tab || !tab.id) {
        summaryEl.textContent = "未找到活动标签页。";
        return;
      }
      chrome.tabs.sendMessage(tab.id, { type: "EXTRACT_CURRENT_PAGE" }, (res) => {
        if (chrome.runtime.lastError || !res) {
          summaryEl.textContent = "请在国知局（pss-system / epub.cnipa.gov.cn）或 Google Patents 页面使用本插件。";
          return;
        }
        detectedPatents = Array.isArray(res.patents) ? res.patents : [];
        renderPreview(detectedPatents, res.selectionMode);
      });
    });
  }

  document.getElementById("btn-clip").addEventListener("click", () => {
    const statusEl = document.getElementById("clip-status");
    const openLink = document.getElementById("open-innoforge-link");
    const btnClip = document.getElementById("btn-clip");
    openLink.style.display = "none";
    if (!detectedPatents.length) return;

    btnClip.disabled = true;
    setStatus(statusEl, `⏳ 正在收录 ${detectedPatents.length} 件专利...`, "");
    chrome.runtime.sendMessage(
      { type: "CLIP_PATENTS", payload: { patents: detectedPatents } },
      (res) => {
        btnClip.disabled = false;
        if (chrome.runtime.lastError) {
          setStatus(statusEl, `❌ 扩展通信失败：${chrome.runtime.lastError.message}`, "err");
          return;
        }
        if (!res || !res.ok) {
          setStatus(statusEl, `❌ ${res && res.message ? res.message : "收录失败"}`, "err");
          return;
        }
        setStatus(statusEl, `✅ ${res.message}`, "ok");
        const base = res.serverUrl || "http://127.0.0.1:3001";
        const saved = Array.isArray(res.saved) ? res.saved : [];
        openLink.href = saved.length === 1 && saved[0].detail_url
          ? `${base}${saved[0].detail_url}`
          : `${base}/search`;
        openLink.textContent = saved.length === 1 ? "↗ 在创研台打开该专利详情" : "↗ 在创研台打开查看";
        openLink.style.display = "inline-block";
      }
    );
  });

  document.getElementById("btn-test-conn").addEventListener("click", () => {
    const cfgStatus = document.getElementById("cfg-status");
    setStatus(cfgStatus, "⏳ 正在测试连接...", "");
    chrome.runtime.sendMessage(
      { type: "TEST_CONNECTION", config: readFormConfig() },
      (res) => {
        if (!res || !res.ok) {
          setStatus(cfgStatus, `❌ ${res && res.message ? res.message : "连接失败"}`, "err");
          return;
        }
        setStatus(cfgStatus, `✅ 已连通创研台 v${res.version || "0.9.x"}`, "ok");
      }
    );
  });

  document.getElementById("btn-save-cfg").addEventListener("click", () => {
    const cfgStatus = document.getElementById("cfg-status");
    chrome.runtime.sendMessage(
      { type: "SAVE_CONFIG", config: readFormConfig() },
      (res) => {
        if (!res || !res.ok) {
          setStatus(cfgStatus, `❌ 保存失败：${res && res.message ? res.message : ""}`, "err");
          return;
        }
        setStatus(cfgStatus, "✅ 配置已保存", "ok");
      }
    );
  });

  loadConfig();
  scanActiveTab();
})();
