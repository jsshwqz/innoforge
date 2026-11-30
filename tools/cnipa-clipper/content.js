(function () {
  "use strict";

  if (window.__innoforgeClipperInjected) return;
  window.__innoforgeClipperInjected = true;

  const ROOT_ID = "innoforge-cnipa-clipper-root";
  let lastRefreshAt = 0;
  let refreshTimer = null;
  let hideTimer = null;

  function detectNow() {
    if (!window.InnoForgeExtractor || typeof window.InnoForgeExtractor.extractPatentsFromDocument !== "function") {
      return { patents: [], selectionMode: "none", pageUrl: window.location.href };
    }
    return window.InnoForgeExtractor.extractPatentsFromDocument(document, window.location.href);
  }

  function createShadowUi() {
    if (document.getElementById(ROOT_ID)) return null;
    const host = document.createElement("div");
    host.id = ROOT_ID;
    const shadow = host.attachShadow({ mode: "open" });

    const style = document.createElement("style");
    style.textContent = [
      ":host { all: initial; }",
      ".wrap { position: fixed; right: 18px; bottom: 18px; z-index: 2147483640; font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; display: flex; flex-direction: column; align-items: flex-end; gap: 8px; }",
      ".toast { max-width: 340px; padding: 10px 12px; border-radius: 10px; background: #161b22; color: #e6edf3; border: 1px solid #30363d; box-shadow: 0 8px 24px rgba(0,0,0,0.45); font-size: 12.5px; line-height: 1.5; display: none; }",
      ".toast.show { display: block; }",
      ".toast.ok { border-color: #238636; }",
      ".toast.err { border-color: #da3633; color: #ffa198; }",
      ".toast-link { display: inline-block; margin-left: 8px; color: #58a6ff; text-decoration: none; font-weight: 600; }",
      ".toast-link:hover { text-decoration: underline; }",
      ".pill { display: inline-flex; align-items: center; gap: 6px; padding: 6px 10px; border-radius: 999px; background: #0d1117; border: 1px solid #58a6ff; box-shadow: 0 6px 20px rgba(0,0,0,0.4); }",
      ".btn-clip { appearance: none; border: none; background: transparent; color: #e6edf3; font-size: 13px; font-weight: 600; cursor: pointer; display: inline-flex; align-items: center; gap: 6px; padding: 2px 4px; }",
      ".btn-clip:disabled { opacity: 0.6; cursor: wait; }",
      ".badge { background: #1f6feb; color: #ffffff; border-radius: 999px; padding: 1px 7px; font-size: 11px; font-weight: 700; }",
      ".btn-close { appearance: none; border: none; background: transparent; color: #8b949e; font-size: 14px; cursor: pointer; padding: 0 4px; line-height: 1; }",
      ".btn-close:hover { color: #e6edf3; }",
      ".mini { display: none; width: 38px; height: 38px; border-radius: 999px; background: #0d1117; color: #e6edf3; border: 1px solid #58a6ff; cursor: pointer; font-size: 16px; box-shadow: 0 6px 16px rgba(0,0,0,0.35); align-items: center; justify-content: center; }",
      ".wrap.collapsed .pill { display: none; }",
      ".wrap.collapsed .mini { display: inline-flex; }"
    ].join("\n");

    const wrap = document.createElement("div");
    wrap.className = "wrap";

    const toast = document.createElement("div");
    toast.className = "toast";

    const toastMsg = document.createElement("span");
    const toastLink = document.createElement("a");
    toastLink.className = "toast-link";
    toastLink.target = "_blank";
    toastLink.rel = "noopener noreferrer";
    toastLink.style.display = "none";
    toast.appendChild(toastMsg);
    toast.appendChild(toastLink);

    const pill = document.createElement("div");
    pill.className = "pill";

    const btnClip = document.createElement("button");
    btnClip.type = "button";
    btnClip.className = "btn-clip";
    const btnIcon = document.createElement("span");
    btnIcon.textContent = "📥";
    const btnText = document.createElement("span");
    btnText.textContent = "收录到创研台";
    const badge = document.createElement("span");
    badge.className = "badge";
    badge.textContent = "0";
    badge.style.display = "none";
    btnClip.appendChild(btnIcon);
    btnClip.appendChild(btnText);
    btnClip.appendChild(badge);

    const btnClose = document.createElement("button");
    btnClose.type = "button";
    btnClose.className = "btn-close";
    btnClose.title = "收起";
    btnClose.textContent = "×";

    pill.appendChild(btnClip);
    pill.appendChild(btnClose);

    const mini = document.createElement("button");
    mini.type = "button";
    mini.className = "mini";
    mini.title = "展开创研台收录助手";
    mini.textContent = "📥";

    wrap.appendChild(toast);
    wrap.appendChild(pill);
    wrap.appendChild(mini);

    shadow.appendChild(style);
    shadow.appendChild(wrap);
    (document.documentElement || document.body).appendChild(host);

    function showToast(text, kind, linkHref, linkLabel) {
      if (hideTimer) clearTimeout(hideTimer);
      toast.className = `toast show ${kind || ""}`.trim();
      toastMsg.textContent = text;
      if (linkHref && linkLabel) {
        toastLink.href = linkHref;
        toastLink.textContent = linkLabel;
        toastLink.style.display = "inline-block";
      } else {
        toastLink.style.display = "none";
        toastLink.removeAttribute("href");
      }
      hideTimer = setTimeout(() => {
        toast.className = "toast";
      }, 9000);
    }

    function updateBadge() {
      const detected = detectNow();
      const count = detected.patents.length;
      if (count > 0) {
        badge.textContent = detected.selectionMode === "checked" ? `已选 ${count}` : String(count);
        badge.style.display = "inline-block";
      } else {
        badge.style.display = "none";
      }
      return detected;
    }

    btnClip.addEventListener("mouseenter", () => {
      updateBadge();
    });

    btnClip.addEventListener("click", () => {
      const detected = updateBadge();
      if (!detected.patents.length) {
        showToast("❌ 当前页未识别到专利条目，请先打开检索结果或专利详情页。", "err");
        return;
      }
      btnClip.disabled = true;
      showToast(`⏳ 正在向本机创研台收录 ${detected.patents.length} 件专利...`, "");
      chrome.runtime.sendMessage(
        {
          type: "CLIP_PATENTS",
          payload: { patents: detected.patents }
        },
        (res) => {
          btnClip.disabled = false;
          if (chrome.runtime.lastError) {
            showToast(`❌ 扩展通信异常：${chrome.runtime.lastError.message}`, "err");
            return;
          }
          if (!res || !res.ok) {
            showToast(res && res.message ? `❌ ${res.message}` : "❌ 收录失败", "err");
            return;
          }
          const saved = Array.isArray(res.saved) ? res.saved : [];
          const base = res.serverUrl || "http://127.0.0.1:3001";
          const linkUrl = saved.length === 1 && saved[0].detail_url
            ? `${base}${saved[0].detail_url}`
            : `${base}/search`;
          const linkText = saved.length === 1 ? "↗ 打开专利详情" : "↗ 打开创研台查看";
          showToast(`✅ ${res.message || `已收录 ${res.imported} 件`}`, "ok", linkUrl, linkText);
        }
      );
    });

    btnClose.addEventListener("click", () => {
      wrap.classList.add("collapsed");
    });
    mini.addEventListener("click", () => {
      wrap.classList.remove("collapsed");
      updateBadge();
    });

    return { updateBadge };
  }

  const ui = createShadowUi();
  if (ui) {
    setTimeout(() => ui.updateBadge(), 900);
    const observer = new MutationObserver(() => {
      const now = Date.now();
      if (now - lastRefreshAt < 1500) {
        if (!refreshTimer) {
          refreshTimer = setTimeout(() => {
            refreshTimer = null;
            lastRefreshAt = Date.now();
            ui.updateBadge();
          }, 1500);
        }
        return;
      }
      lastRefreshAt = now;
      ui.updateBadge();
    });
    if (document.body) {
      observer.observe(document.body, { childList: true, subtree: true });
    }
  }

  chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
    if (msg && msg.type === "EXTRACT_CURRENT_PAGE") {
      sendResponse(detectNow());
      return true;
    }
    return false;
  });
})();
