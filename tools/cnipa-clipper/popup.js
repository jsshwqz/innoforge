"use strict";

(function () {
  let detectedPatents = [];
  let selectedIndices = new Set();
  let currentSelectionMode = "none";

  function setStatus(el, text, kind) {
    el.textContent = text || "";
    el.className = `status ${kind || ""}`.trim();
  }

  function refreshSelectionSummary() {
    const summaryEl = document.getElementById("detect-summary");
    const btnClip = document.getElementById("btn-clip");
    const total = detectedPatents.length;
    const selectedCount = selectedIndices.size;

    if (total === 0) {
      btnClip.disabled = true;
      btnClip.textContent = "📥 一键收录到本机创研台";
      return;
    }

    const modeHint = currentSelectionMode === "checked" ? "（来自网页已勾选条目）" : "";
    summaryEl.textContent = `已识别 ${total} 件，当前已选 ${selectedCount} 件${modeHint}`;
    btnClip.disabled = selectedCount === 0;
    btnClip.textContent = selectedCount > 0
      ? `📥 收录已选 (${selectedCount}) 件到创研台`
      : "请至少勾选 1 件专利";
  }

  function renderPreview(patents, selectionMode) {
    const summaryEl = document.getElementById("detect-summary");
    const listEl = document.getElementById("preview-list");
    const toolbarEl = document.getElementById("sel-toolbar");
    listEl.textContent = "";
    currentSelectionMode = selectionMode || "none";
    selectedIndices = new Set();

    if (!patents || patents.length === 0) {
      summaryEl.textContent = "当前标签页未检测到国知局/专利条目（请先打开国知局检索结果或详情页）。";
      toolbarEl.classList.remove("show");
      refreshSelectionSummary();
      return;
    }

    toolbarEl.classList.add("show");
    patents.forEach((item, idx) => {
      selectedIndices.add(idx);

      const row = document.createElement("label");
      row.className = "preview-item";

      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.checked = true;
      cb.dataset.index = String(idx);
      cb.addEventListener("change", () => {
        if (cb.checked) selectedIndices.add(idx);
        else selectedIndices.delete(idx);
        refreshSelectionSummary();
      });

      const body = document.createElement("div");
      body.className = "preview-body";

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

      body.appendChild(top);
      body.appendChild(title);
      row.appendChild(cb);
      row.appendChild(body);
      listEl.appendChild(row);
    });

    refreshSelectionSummary();
  }

  function syncAllCheckboxes(checked) {
    const listEl = document.getElementById("preview-list");
    const boxes = listEl.querySelectorAll('input[type="checkbox"]');
    selectedIndices = new Set();
    boxes.forEach((cb) => {
      cb.checked = checked;
      if (checked && cb.dataset.index !== undefined) {
        selectedIndices.add(Number(cb.dataset.index));
      }
    });
    refreshSelectionSummary();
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

  document.getElementById("btn-select-all").addEventListener("click", () => {
    syncAllCheckboxes(true);
  });

  document.getElementById("btn-select-none").addEventListener("click", () => {
    syncAllCheckboxes(false);
  });

  document.getElementById("btn-rescan").addEventListener("click", () => {
    scanActiveTab();
  });

  document.getElementById("btn-clear-page").addEventListener("click", () => {
    const statusEl = document.getElementById("clip-status");
    chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
      const tab = tabs && tabs[0];
      if (!tab || !tab.id) return;
      chrome.tabs.sendMessage(tab.id, { type: "CLEAR_PAGE_SELECTION" }, (res) => {
        if (chrome.runtime.lastError) {
          setStatus(statusEl, `❌ 清除网页勾选失败：${chrome.runtime.lastError.message}`, "err");
          return;
        }
        const cleared = res && typeof res.cleared === "number" ? res.cleared : 0;
        setStatus(statusEl, cleared > 0 ? `🧹 已取消网页上 ${cleared} 条勾选` : "当前网页无已勾选专利框", "ok");
        scanActiveTab();
      });
    });
  });

  document.getElementById("btn-clip").addEventListener("click", () => {
    const statusEl = document.getElementById("clip-status");
    const openLink = document.getElementById("open-innoforge-link");
    const btnClip = document.getElementById("btn-clip");
    openLink.style.display = "none";

    const chosen = detectedPatents.filter((_item, idx) => selectedIndices.has(idx));
    if (!chosen.length) return;

    btnClip.disabled = true;
    setStatus(statusEl, `⏳ 正在收录已选 ${chosen.length} 件专利...`, "");
    chrome.runtime.sendMessage(
      { type: "CLIP_PATENTS", payload: { patents: chosen } },
      (res) => {
        btnClip.disabled = false;
        refreshSelectionSummary();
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
