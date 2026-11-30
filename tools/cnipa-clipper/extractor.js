(function (globalScope) {
  "use strict";

  const MAX_CLIP_ITEMS = 200;

  function cleanText(value) {
    if (value === null || value === undefined) return "";
    return String(value).replace(/\u00a0/g, " ").replace(/[ \t\r]+/g, " ").trim();
  }

  function cleanMultilineText(value) {
    if (value === null || value === undefined) return "";
    return String(value)
      .replace(/\u00a0/g, " ")
      .replace(/\r/g, "")
      .replace(/[ \t]+\n/g, "\n")
      .replace(/\n{3,}/g, "\n\n")
      .trim();
  }

  function normalizePatentNumber(raw) {
    const cleaned = cleanText(raw).toUpperCase().replace(/[^A-Z0-9.]/g, "");
    if (!cleaned) return "";
    if (/^(?:CN|ZL|US|EP|WO|JP|KR)\d{6,14}[A-Z]?\d?(?:\.[0-9X])?$/.test(cleaned)) {
      return cleaned.replace(/^ZL/, "CN");
    }
    const embedded = cleanText(raw)
      .toUpperCase()
      .match(/\b((?:CN|ZL|US|EP|WO|JP|KR)\s*\d{6,14}(?:\s*[A-Z]\d?|\.[0-9X])?)\b/);
    if (embedded && embedded[1]) {
      return embedded[1].replace(/\s+/g, "").replace(/^ZL/, "CN");
    }
    const bareApp = cleaned.match(/^(\d{8,13})(?:\.([0-9X]))?$/);
    if (bareApp) {
      return bareApp[2] ? `${bareApp[1]}.${bareApp[2]}` : bareApp[1];
    }
    return "";
  }

  function canonicalPatentKey(raw) {
    const norm = normalizePatentNumber(raw);
    if (!norm) return "";
    const noDot = norm.replace(/\./g, "");
    const m = noDot.match(/^([A-Z]{2}\d{6,14})/);
    if (m) return m[1];
    return noDot;
  }

  function cleanDate(raw) {
    const text = cleanText(raw);
    if (!text) return "";
    const iso = text.match(/(\d{4})[.\-\/年](\d{1,2})[.\-\/月](\d{1,2})/);
    if (iso) {
      const m = iso[2].padStart(2, "0");
      const d = iso[3].padStart(2, "0");
      return `${iso[1]}-${m}-${d}`;
    }
    const compact = text.match(/\b(\d{4})(\d{2})(\d{2})\b/);
    if (compact) {
      return `${compact[1]}-${compact[2]}-${compact[3]}`;
    }
    return "";
  }

  function splitIpcCodes(raw) {
    if (!raw) return [];
    const list = Array.isArray(raw)
      ? raw
      : String(raw).split(/[;；,，\n\t]+/);
    const seen = new Set();
    const out = [];
    for (const part of list) {
      const normalized = cleanText(part)
        .toUpperCase()
        .replace(/\(\d{4}\.\d{2}\)/g, "")
        .replace(/\s+/g, "");
      if (/^[A-H]\d{2}[A-Z](?:\d{1,4}\/\d{1,5})?$/.test(normalized) && !seen.has(normalized)) {
        seen.add(normalized);
        out.push(normalized);
      }
    }
    return out;
  }

  const FIELD_LABELS = [
    ["title", ["发明名称", "实用新型名称", "外观设计名称", "名称", "专利名称"]],
    ["patent_number", ["公开（公告）号", "公开(公告)号", "公告号", "公开号", "公布号", "文献号"]],
    ["application_number", ["申请号", "专利申请号"]],
    ["publication_date", ["公开（公告）日", "公开(公告)日", "公告日", "公开日", "公布日", "授权公告日"]],
    ["filing_date", ["申请日", "申请日期"]],
    ["grant_date", ["授权公告日", "授权日"]],
    ["applicant", ["申请人", "专利权人", "当前权利人", "申请（专利权）人", "申请(专利权)人"]],
    ["inventor", ["发明人", "设计人", "发明（设计）人"]],
    ["ipc_codes", ["主分类号", "IPC分类号", "IPC", "分类号", "国际专利分类号"]],
    ["legal_status", ["当前法律状态", "法律状态", "案件状态", "法律状态/事件"]],
    ["abstract_text", ["摘要", "说明书摘要"]],
    ["claims", ["主权项", "权利要求书", "权利要求"]],
    ["description", ["说明书", "具体实施方式", "背景技术"]]
  ];

  function mapLabelToField(labelText) {
    const clean = cleanText(labelText).replace(/[：:\s]+$/g, "");
    if (!clean) return "";
    for (const [field, aliases] of FIELD_LABELS) {
      for (const alias of aliases) {
        if (clean === alias || clean.includes(alias)) {
          return field;
        }
      }
    }
    return "";
  }

  function assignField(target, field, value) {
    const text = field === "claims" || field === "description" || field === "abstract_text"
      ? cleanMultilineText(value)
      : cleanText(value);
    if (!text) return;
    if (field === "patent_number") {
      const norm = normalizePatentNumber(text);
      if (norm && !target.patent_number) target.patent_number = norm;
      return;
    }
    if (field === "application_number") {
      const norm = normalizePatentNumber(text);
      if (norm && !target.application_number) target.application_number = norm;
      return;
    }
    if (field === "publication_date" || field === "filing_date" || field === "grant_date") {
      const d = cleanDate(text);
      if (d && !target[field]) target[field] = d;
      return;
    }
    if (field === "ipc_codes") {
      const codes = splitIpcCodes(text);
      if (codes.length > 0) {
        const merged = new Set([...(target.ipc_codes || []), ...codes]);
        target.ipc_codes = Array.from(merged);
      }
      return;
    }
    if (!target[field] || text.length > target[field].length) {
      target[field] = text;
    }
  }

  function extractFromLabeledText(rawText, pageUrl) {
    const text = cleanMultilineText(rawText);
    if (!text) return null;
    const item = {
      patent_number: "",
      application_number: "",
      title: "",
      abstract_text: "",
      claims: "",
      description: "",
      applicant: "",
      inventor: "",
      filing_date: "",
      publication_date: "",
      grant_date: "",
      ipc_codes: [],
      legal_status: "",
      source_url: cleanText(pageUrl),
      source: pageUrl && pageUrl.includes("patents.google.com") ? "google_patents_clipper" : "cnipa_clipper"
    };

    const allLabels = [];
    for (const [field, aliases] of FIELD_LABELS) {
      for (const alias of aliases) {
        allLabels.push({ field, alias });
      }
    }
    allLabels.sort((a, b) => b.alias.length - a.alias.length);
    const escapedAliases = allLabels.map((x) => x.alias.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
    const labelRegex = new RegExp(`(?:^|[\\n\\r\\t]|\\s{2,})(${escapedAliases.join("|")})\\s*[：:]?\\s*`, "g");

    const matches = [];
    let m;
    while ((m = labelRegex.exec(text)) !== null) {
      const alias = m[1];
      const fieldObj = allLabels.find((x) => x.alias === alias);
      if (!fieldObj) continue;
      matches.push({
        field: fieldObj.field,
        start: m.index + m[0].length,
        labelStart: m.index
      });
    }

    for (let i = 0; i < matches.length; i += 1) {
      const cur = matches[i];
      const nextStart = i + 1 < matches.length ? matches[i + 1].labelStart : text.length;
      let val = text.slice(cur.start, nextStart).trim();
      if (cur.field !== "claims" && cur.field !== "description" && cur.field !== "abstract_text") {
        val = val.split(/\n/)[0].trim();
      }
      assignField(item, cur.field, val);
    }

    if (!item.patent_number) {
      const pnMatch = text.match(/\b((?:CN|ZL|US|EP|WO|JP|KR)\s*\d{6,14}\s*[A-Z]?\d?)\b/i);
      if (pnMatch && pnMatch[1]) {
        item.patent_number = normalizePatentNumber(pnMatch[1]);
      }
    }
    if (!item.patent_number && item.application_number) {
      item.patent_number = item.application_number;
    }
    if (!item.title) {
      const firstLines = text.split(/\n/).map(cleanText).filter(Boolean);
      const candidate = firstLines.find((line) => line.length >= 4 && line.length <= 120 && !/^(?:公开|申请|分类|IPC|摘要|法律)/.test(line));
      if (candidate) item.title = candidate;
    }
    if (!item.patent_number) return null;
    return item;
  }

  function safeQueryAll(root, selector) {
    if (!root || typeof root.querySelectorAll !== "function") return [];
    try {
      return Array.from(root.querySelectorAll(selector));
    } catch (_) {
      return [];
    }
  }

  function safeQuery(root, selector) {
    if (!root || typeof root.querySelector !== "function") return null;
    try {
      return root.querySelector(selector);
    } catch (_) {
      return null;
    }
  }

  function extractGooglePatent(doc, pageUrl) {
    const metas = safeQueryAll(doc, "meta");
    const item = {
      patent_number: "",
      application_number: "",
      title: "",
      abstract_text: "",
      claims: "",
      description: "",
      applicant: "",
      inventor: "",
      filing_date: "",
      publication_date: "",
      grant_date: "",
      ipc_codes: [],
      legal_status: "",
      source_url: cleanText(pageUrl),
      source: "google_patents_clipper"
    };

    const urlMatch = String(pageUrl || "").match(/\/patent\/([A-Z]{2}\d+[A-Z]?\d?)/i);
    if (urlMatch && urlMatch[1]) {
      item.patent_number = normalizePatentNumber(urlMatch[1]);
    }
    const pubNode = safeQuery(doc, '[itemprop="publicationNumber"]');
    if (pubNode && pubNode.textContent) {
      item.patent_number = normalizePatentNumber(pubNode.textContent) || item.patent_number;
    }

    const inventors = [];
    const applicants = [];
    for (const meta of metas) {
      const name = cleanText(meta.getAttribute && meta.getAttribute("name")).toLowerCase();
      const scheme = cleanText(meta.getAttribute && meta.getAttribute("scheme")).toLowerCase();
      const content = cleanText(meta.getAttribute && meta.getAttribute("content"));
      if (!content) continue;
      if (name === "dc.title" && !item.title) item.title = content;
      if (name === "dc.contributor") {
        if (scheme === "assignee") applicants.push(content);
        else inventors.push(content);
      }
      if (name === "dc.date") {
        const d = cleanDate(content);
        if (d) {
          if (scheme.includes("issue") || scheme.includes("publication")) item.publication_date = item.publication_date || d;
          else if (scheme.includes("filing") || scheme.includes("dateSubmitted")) item.filing_date = item.filing_date || d;
        }
      }
    }

    const titleEl = safeQuery(doc, '[itemprop="title"], span[itemprop="title"], h1#title');
    if (titleEl && titleEl.textContent) {
      item.title = cleanText(titleEl.textContent) || item.title;
    }
    const absEl = safeQuery(doc, 'section[itemprop="abstract"], [itemprop="abstract"]');
    if (absEl && absEl.textContent) {
      item.abstract_text = cleanMultilineText(absEl.textContent.replace(/^Abstract\s*/i, ""));
    }
    const claimsEl = safeQuery(doc, 'section[itemprop="claims"], [itemprop="claims"]');
    if (claimsEl && claimsEl.textContent) {
      item.claims = cleanMultilineText(claimsEl.textContent);
    }
    const descEl = safeQuery(doc, 'section[itemprop="description"], [itemprop="description"]');
    if (descEl && descEl.textContent) {
      item.description = cleanMultilineText(descEl.textContent).slice(0, 60000);
    }
    const legalEl = safeQuery(doc, '[itemprop="legalStatusIfi"], [itemprop="status"]');
    if (legalEl && legalEl.textContent) {
      item.legal_status = cleanText(legalEl.textContent);
    }
    for (const el of safeQueryAll(doc, '[itemprop="assigneeOriginal"], [itemprop="assigneeCurrent"]')) {
      const t = cleanText(el.textContent);
      if (t && !applicants.includes(t)) applicants.push(t);
    }
    for (const el of safeQueryAll(doc, '[itemprop="inventor"]')) {
      const t = cleanText(el.textContent);
      if (t && !inventors.includes(t)) inventors.push(t);
    }
    const ipcRaw = safeQueryAll(doc, '[itemprop="classifications"] [itemprop="Code"], [itemprop="code"]')
      .map((el) => cleanText(el.textContent))
      .filter(Boolean);
    item.ipc_codes = splitIpcCodes(ipcRaw);
    item.applicant = applicants.join("; ");
    item.inventor = inventors.join("; ");

    if (!item.patent_number) return null;
    return item;
  }

  function extractStructuredPairs(root, target) {
    for (const tr of safeQueryAll(root, "tr")) {
      const cells = safeQueryAll(tr, "th, td");
      if (cells.length >= 2) {
        for (let i = 0; i + 1 < cells.length; i += 2) {
          const field = mapLabelToField(cells[i].textContent);
          if (field) assignField(target, field, cells[i + 1].textContent);
        }
      }
    }
    for (const dl of safeQueryAll(root, "dl")) {
      const dts = safeQueryAll(dl, "dt");
      const dds = safeQueryAll(dl, "dd");
      const count = Math.min(dts.length, dds.length);
      for (let i = 0; i < count; i += 1) {
        const field = mapLabelToField(dts[i].textContent);
        if (field) assignField(target, field, dds[i].textContent);
      }
    }
  }

  function extractSingleContainer(container, pageUrl) {
    const rawText = container.innerText !== undefined ? container.innerText : container.textContent;
    const item = extractFromLabeledText(rawText || "", pageUrl) || {
      patent_number: "",
      application_number: "",
      title: "",
      abstract_text: "",
      claims: "",
      description: "",
      applicant: "",
      inventor: "",
      filing_date: "",
      publication_date: "",
      grant_date: "",
      ipc_codes: [],
      legal_status: "",
      source_url: cleanText(pageUrl),
      source: "cnipa_clipper"
    };

    extractStructuredPairs(container, item);

    const titleNode = safeQuery(container, ".item-title, .patent-title, .title, h1, h2, h3, a[title]");
    if (titleNode) {
      const t = cleanText(titleNode.getAttribute && titleNode.getAttribute("title") ? titleNode.getAttribute("title") : titleNode.textContent);
      if (t && (!item.title || t.length <= 160)) {
        item.title = t;
      }
    }
    if (!item.patent_number && item.application_number) {
      item.patent_number = item.application_number;
    }
    if (!item.patent_number) return null;
    return item;
  }

  function extractPatentsFromDocument(doc, pageUrl) {
    const url = cleanText(pageUrl);
    if (!doc) {
      return { patents: [], selectionMode: "none", pageUrl: url };
    }

    if (url.includes("patents.google.com/patent/")) {
      const gp = extractGooglePatent(doc, url);
      return {
        patents: gp ? [gp] : [],
        selectionMode: "detail",
        pageUrl: url
      };
    }

    const listSelectors = [
      ".item-content",
      ".result-item",
      ".patent-list-item",
      ".patent-item",
      "li.item",
      '[class*="list-item"]',
      "tbody tr"
    ];

    let candidates = [];
    for (const sel of listSelectors) {
      const found = safeQueryAll(doc, sel).filter((el) => {
        const txt = cleanText(el.innerText !== undefined ? el.innerText : el.textContent);
        return /(?:CN|ZL)\s*\d{6,14}|[A-Z]{2}\d{6,14}|\d{8,13}\.[0-9X]/i.test(txt) && txt.length >= 20;
      });
      if (found.length > 0) {
        candidates = found;
        break;
      }
    }

    // Filter out wrapper rows that contain child candidate rows
    if (candidates.length > 1) {
      candidates = candidates.filter((el) => !candidates.some((other) => other !== el && typeof el.contains === "function" && el.contains(other)));
    }

    let selectionMode = "detail";
    if (candidates.length >= 2) {
      const checkedOnly = candidates.filter((el) => {
        const cb = safeQuery(el, 'input[type="checkbox"]:checked, .is-checked input[type="checkbox"]');
        return Boolean(cb);
      });
      if (checkedOnly.length > 0) {
        candidates = checkedOnly;
        selectionMode = "checked";
      } else {
        selectionMode = "visible";
      }
    }

    const dedup = new Map();
    for (const el of candidates) {
      const parsed = extractSingleContainer(el, url);
      if (!parsed) continue;
      const key = canonicalPatentKey(parsed.patent_number) || parsed.patent_number;
      if (key && !dedup.has(key)) {
        dedup.set(key, parsed);
      }
      if (dedup.size >= MAX_CLIP_ITEMS) break;
    }

    if (dedup.size === 0 && doc.body) {
      const detail = extractSingleContainer(doc.body, url);
      if (detail) {
        const key = canonicalPatentKey(detail.patent_number) || detail.patent_number;
        if (key) dedup.set(key, detail);
      }
    }

    return {
      patents: Array.from(dedup.values()),
      selectionMode,
      pageUrl: url
    };
  }

  const api = {
    normalizePatentNumber,
    canonicalPatentKey,
    cleanDate,
    splitIpcCodes,
    extractFromLabeledText,
    extractPatentsFromDocument
  };

  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  }
  if (globalScope) {
    globalScope.InnoForgeExtractor = api;
  }
})(typeof window !== "undefined" ? window : globalThis);
