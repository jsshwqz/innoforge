(function (globalScope) {
  "use strict";

  const MAX_CLIP_ITEMS = 200;
  const MAX_DRAWING_IMAGES = 12;
  const MAX_DATA_URL_LEN = 450000;

  const CNIPA_LEGAL_NOISE = new Set([
    "同族",
    "引证",
    "附图",
    "全文",
    "权利要求",
    "说明书",
    "著录项目",
    "PDF",
    "查看",
    "详情",
    "下载"
  ]);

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

  // 区分「公开（公告）号」（通常带尾缀字母且数字 6-11 位）与「申请号」（通常 12-13 位且可能含校验点），
  // 避免同一张国知局卡片同时显示公开号+申请号时被误判为「多条容器」。
  function extractDistinctPubNumbers(text) {
    const pubs = new Set();
    const raw = String(text || "");
    const re = /(?:CN|ZL|US|EP|WO|JP|KR)\s*\d{6,11}\s*[A-Z]\d?\b/gi;
    let m;
    while ((m = re.exec(raw)) !== null) {
      const k = canonicalPatentKey(m[0]);
      if (k) pubs.add(k);
    }
    return pubs;
  }

  function extractDistinctAppNumbers(text) {
    const apps = new Set();
    const raw = String(text || "");
    const re = /(?:CN|ZL)?\s*(?:19|20)\d{10}(?:\.[0-9X])?|\b\d{12,13}\.[0-9X]\b/gi;
    let m;
    while ((m = re.exec(raw)) !== null) {
      const digits = m[0].replace(/^(?:CN|ZL)/i, "").replace(/[^0-9]/g, "");
      if (digits.length >= 12) {
        apps.add(digits.slice(0, 12));
      }
    }
    return apps;
  }

  function extractDistinctPatentKeys(text) {
    const keys = new Set(extractDistinctPubNumbers(text));
    for (const app of extractDistinctAppNumbers(text)) {
      keys.add(app);
    }
    return keys;
  }

  function countDistinctPatentKeys(text) {
    return extractDistinctPatentKeys(text).size;
  }

  function isSinglePatentCardText(text) {
    const pubs = extractDistinctPubNumbers(text);
    const apps = extractDistinctAppNumbers(text);
    return (pubs.size >= 1 || apps.size >= 1) && pubs.size <= 1 && apps.size <= 1;
  }

  function isMultiPatentContainerText(text) {
    const pubs = extractDistinctPubNumbers(text);
    const apps = extractDistinctAppNumbers(text);
    return pubs.size >= 2 || apps.size >= 2;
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
    ["publication_date", ["公开（公告）日", "公开(公告)日", "公告日", "公开日", "公布日"]],
    ["filing_date", ["申请日", "申请日期"]],
    ["grant_date", ["授权公告日", "授权日"]],
    ["applicant", ["申请人", "专利权人", "当前权利人", "申请（专利权）人", "申请(专利权)人"]],
    ["inventor", ["发明人", "设计人", "发明（设计）人"]],
    ["ipc_codes", ["主分类号", "IPC分类号", "IPC", "分类号", "国际专利分类号"]],
    ["legal_status", ["当前法律状态", "法律状态", "案件状态", "法律状态/事件"]],
    ["abstract_text", ["摘要", "说明书摘要"]],
    ["claims", ["主权项", "权利要求书", "权利要求"]],
    ["description", ["说明书", "具体实施方式", "背景技术", "技术领域", "发明内容", "附图说明"]]
  ];

  const DESCRIPTION_SECTION_ALIASES = new Set([
    "技术领域",
    "背景技术",
    "发明内容",
    "附图说明",
    "具体实施方式"
  ]);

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

  function isLegalNoise(text) {
    const t = cleanText(text);
    if (!t) return true;
    return CNIPA_LEGAL_NOISE.has(t) || CNIPA_LEGAL_NOISE.has(t.toUpperCase());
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
    if (field === "legal_status") {
      if (isLegalNoise(text)) return;
    }
    if (field === "description") {
      if (!target.description) {
        target.description = text;
      } else if (!target.description.includes(text)) {
        target.description = `${target.description}\n${text}`;
      }
      return;
    }
    if (field === "inventor" || field === "applicant") {
      if (target[field] && text.length > 100) return;
      if (!target[field] && text.length > 120) return;
    }
    if (field === "title" && target.title && text.length > 120) {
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
      images: [],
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
    const labelRegex = new RegExp(`(?:^|[\\n\\r\\t]|\\s{2,})(${escapedAliases.join("|")})(\\s*[：:])?\\s*`, "g");

    const matches = [];
    let m;
    while ((m = labelRegex.exec(text)) !== null) {
      const alias = m[1];
      const hasColon = Boolean(m[2]);
      const fieldObj = allLabels.find((x) => x.alias === alias);
      if (!fieldObj) continue;
      const isLongField =
        fieldObj.field === "claims" ||
        fieldObj.field === "description" ||
        fieldObj.field === "abstract_text";
      const matchEnd = m.index + m[0].length;
      const restOfLine = text.slice(matchEnd).split(/\n/, 1)[0].trim();
      // 非正文元数据字段必须带显式冒号或独立成行（防正文换行后出现“发明人经过大量实验...”覆盖发明人）(#327)
      if (!isLongField && !hasColon && restOfLine.length > 0) {
        continue;
      }
      // 说明书内部子标题（技术领域/背景技术/具体实施方式等）整段保留进 description
      const isDescSubHeading = fieldObj.field === "description" && DESCRIPTION_SECTION_ALIASES.has(alias);
      matches.push({
        field: fieldObj.field,
        alias,
        isDescSubHeading,
        start: isDescSubHeading ? m.index : matchEnd,
        labelStart: m.index
      });
    }

    for (let i = 0; i < matches.length; i += 1) {
      const cur = matches[i];
      const nextStart = i + 1 < matches.length ? matches[i + 1].labelStart : text.length;
      let val = text.slice(cur.start, nextStart).trim();
      if (cur.field !== "claims" && cur.field !== "description" && cur.field !== "abstract_text") {
        val = val.split(/\n/).map((s) => s.trim()).find(Boolean) || "";
      }
      assignField(item, cur.field, val);
    }

    if (!item.patent_number) {
      const pnMatch = text.match(/\b((?:CN|ZL|US|EP|WO|JP|KR)\s*\d{6,11}\s*[A-Z]\d?)\b/i);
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

  function elementText(el) {
    if (!el) return "";
    return cleanMultilineText(el.innerText !== undefined ? el.innerText : el.textContent);
  }

  function hasClass(el, name) {
    if (!el) return false;
    if (el.classList && typeof el.classList.contains === "function") {
      return el.classList.contains(name);
    }
    const cls = typeof el.className === "string"
      ? el.className
      : (el.getAttribute && el.getAttribute("class")) || "";
    return cls.split(/\s+/).includes(name);
  }

  function isCheckboxChecked(el) {
    if (!el) return false;
    if (el.checked === true) return true;
    const aria = el.getAttribute && el.getAttribute("aria-checked");
    if (aria === "true") return true;
    if (hasClass(el, "is-checked") || hasClass(el, "ant-checkbox-checked") || hasClass(el, "checked")) {
      return true;
    }
    const inner = safeQuery(el, 'input[type="checkbox"]:checked, .is-checked, .ant-checkbox-checked');
    return Boolean(inner);
  }

  function countCheckboxesInside(el) {
    if (!el) return 0;
    const inputs = safeQueryAll(el, 'input[type="checkbox"]');
    if (inputs.length > 0) return inputs.length;
    return safeQueryAll(el, '[role="checkbox"], .el-checkbox, .ant-checkbox').length;
  }

  function findCardForCheckbox(cb) {
    let cur = cb;
    let best = null;
    for (let hop = 0; hop < 8 && cur && cur.parentElement; hop += 1) {
      const parent = cur.parentElement;
      const tag = (parent.tagName || "").toUpperCase();
      if (tag === "BODY" || tag === "HTML") break;

      const txt = elementText(parent);
      const cbCount = countCheckboxesInside(parent);
      if (isMultiPatentContainerText(txt) || cbCount >= 2) {
        break;
      }
      if (isSinglePatentCardText(txt) && txt.length >= 25) {
        best = parent;
      }
      cur = parent;
    }
    return best;
  }

  function findCardsFromCheckboxes(doc) {
    const rawWidgets = safeQueryAll(doc, 'input[type="checkbox"], [role="checkbox"], .el-checkbox, .ant-checkbox');
    if (rawWidgets.length === 0) {
      return { cards: [], selectionMode: "none" };
    }

    const widgets = rawWidgets.filter((el) => !rawWidgets.some((other) => other !== el && typeof other.contains === "function" && other.contains(el) && other.tagName !== "BODY"));

    const checkedCards = [];
    const allCards = [];
    const seenChecked = new Set();
    const seenAll = new Set();

    for (const w of widgets) {
      const card = findCardForCheckbox(w);
      if (!card) continue;
      if (!seenAll.has(card)) {
        seenAll.add(card);
        allCards.push(card);
      }
      if (isCheckboxChecked(w) && !seenChecked.has(card)) {
        seenChecked.add(card);
        checkedCards.push(card);
      }
    }

    if (checkedCards.length > 0) {
      return { cards: checkedCards, selectionMode: "checked" };
    }
    if (allCards.length >= 2) {
      return { cards: allCards, selectionMode: "visible" };
    }
    return { cards: [], selectionMode: "none" };
  }

  function extractMultipleFromRawText(rawText, pageUrl) {
    const text = cleanMultilineText(rawText);
    if (!text) return [];
    const lines = text.split("\n");
    const anchorIndices = [];
    const pubLabelOnlyRe = /^(?:公开（公告）号|公开\(公告\)号|公告号|公开号|公布号)\s*[：:]?\s*$/;
    const sameLinePubRe = /(?:公开（公告）号|公开\(公告\)号|公告号|公开号|公布号)\s*[：:]?\s*(?:CN|ZL|US|EP|WO|JP|KR)\s*\d{6,11}/i;
    const standalonePubRe = /^(?:CN|ZL|US|EP|WO|JP|KR)\s*\d{6,11}\s*[A-Z]\d?$/i;

    for (let i = 0; i < lines.length; i += 1) {
      const line = lines[i].trim();
      if (sameLinePubRe.test(line)) {
        anchorIndices.push(i);
        continue;
      }
      if (pubLabelOnlyRe.test(line)) {
        // 兼容「公开（公告）号：」后换行才放专利号的排版
        for (let k = i + 1; k <= Math.min(i + 2, lines.length - 1); k += 1) {
          const nextLine = lines[k].trim();
          if (!nextLine) continue;
          if (standalonePubRe.test(nextLine)) {
            anchorIndices.push(i);
          }
          break;
        }
      }
    }

    if (anchorIndices.length < 2) {
      return [];
    }

    const items = [];
    const seen = new Set();
    for (let idx = 0; idx < anchorIndices.length; idx += 1) {
      const anchor = anchorIndices[idx];
      const prevAnchor = idx > 0 ? anchorIndices[idx - 1] : -1;
      const minStart = prevAnchor >= 0
        ? (pubLabelOnlyRe.test(lines[prevAnchor].trim()) ? prevAnchor + 2 : prevAnchor + 1)
        : 0;
      const start = Math.max(minStart, anchor - 3);
      const nextAnchor = idx + 1 < anchorIndices.length ? anchorIndices[idx + 1] : lines.length;
      const minEnd = pubLabelOnlyRe.test(lines[anchor].trim()) ? anchor + 2 : anchor + 1;
      const end = idx + 1 < anchorIndices.length
        ? Math.min(nextAnchor, Math.max(minEnd, nextAnchor - 2))
        : lines.length;
      const chunk = lines.slice(start, end).join("\n");
      const parsed = extractFromLabeledText(chunk, pageUrl);
      if (!parsed) continue;
      const key = canonicalPatentKey(parsed.patent_number) || parsed.patent_number;
      if (key && !seen.has(key)) {
        seen.add(key);
        items.push(parsed);
      }
      if (items.length >= MAX_CLIP_ITEMS) break;
    }
    return items;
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
      images: [],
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
    if (legalEl && legalEl.textContent && !isLegalNoise(legalEl.textContent)) {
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

  function collectDrawingImages(doc) {
    if (!doc || typeof doc.createElement !== "function") return [];
    const imgs = safeQueryAll(doc, "img");
    if (imgs.length === 0) return [];
    const skipPattern = /(logo|icon|avatar|qrcode|captcha|verify|banner|header|footer|loading|spinner)/i;
    const seen = new Set();
    const collected = [];

    for (const img of imgs) {
      if (collected.length >= MAX_DRAWING_IMAGES) break;
      if (!img.complete || (img.naturalWidth || 0) < 120 || (img.naturalHeight || 0) < 120) continue;
      const metaHint = `${img.src || ""} ${img.alt || ""} ${img.className || ""}`;
      if (skipPattern.test(metaHint)) continue;
      const srcKey = cleanText(img.currentSrc || img.src || "");
      if (!srcKey || seen.has(srcKey)) continue;

      try {
        const canvas = doc.createElement("canvas");
        const w = img.naturalWidth;
        const h = img.naturalHeight;
        const scale = w > 1200 ? 1200 / w : 1;
        canvas.width = Math.max(1, Math.round(w * scale));
        canvas.height = Math.max(1, Math.round(h * scale));
        const ctx = canvas.getContext && canvas.getContext("2d");
        if (!ctx) continue;
        ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
        const dataUrl = canvas.toDataURL("image/jpeg", 0.82);
        if (dataUrl && dataUrl.startsWith("data:image/") && dataUrl.length <= MAX_DATA_URL_LEN) {
          seen.add(srcKey);
          collected.push(dataUrl);
        }
      } catch (_) {
        // 跨域未开放 CORS 的图片跳过，不中断收录
      }
    }
    return collected;
  }

  function extractSingleContainer(container, pageUrl) {
    const rawText = elementText(container);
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
      images: [],
      source_url: cleanText(pageUrl),
      source: "cnipa_clipper"
    };

    extractStructuredPairs(container, item);

    if (!item.claims) {
      for (const el of safeQueryAll(container, '[class*="claim"], [id*="claim"]')) {
        const txt = elementText(el);
        if (txt.length >= 20 && txt.length > item.claims.length) {
          item.claims = txt.slice(0, 60000);
        }
      }
    }
    if (!item.description) {
      for (const el of safeQueryAll(container, '[class*="desc"], [id*="desc"], [class*="fulltext"], [class*="specification"]')) {
        const txt = elementText(el);
        if (txt.length >= 40 && txt.length > item.description.length) {
          item.description = txt.slice(0, 60000);
        }
      }
    }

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

    // 策略 A：通过复选框向上定位真实单条专利卡片（公开号/申请号分列计，不误杀双号单卡）
    let { cards: candidates, selectionMode } = findCardsFromCheckboxes(doc);

    // 策略 B：常见列表选择器 + 单条卡片约束
    if (candidates.length === 0) {
      const listSelectors = [
        ".item-content",
        ".result-item",
        ".patent-list-item",
        ".patent-item",
        "li.item",
        '[class*="list-item"]',
        '[class*="result"] > div',
        '[class*="list"] > div',
        '[class*="list"] > li',
        ".el-card",
        "article",
        "tbody tr"
      ];

      for (const sel of listSelectors) {
        const found = safeQueryAll(doc, sel).filter((el) => {
          const txt = elementText(el);
          return txt.length >= 25 && isSinglePatentCardText(txt);
        });
        if (found.length > 0) {
          candidates = found;
          selectionMode = found.length >= 2 ? "visible" : "detail";
          break;
        }
      }

      if (candidates.length > 1) {
        candidates = candidates.filter((el) => !candidates.some((other) => other !== el && typeof el.contains === "function" && el.contains(other)));
        const checkedOnly = candidates.filter((el) => {
          const innerChecks = safeQueryAll(el, 'input[type="checkbox"], [role="checkbox"], .el-checkbox, .ant-checkbox');
          return innerChecks.some(isCheckboxChecked);
        });
        if (checkedOnly.length > 0) {
          candidates = checkedOnly;
          selectionMode = "checked";
        }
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

    // 策略 C：若未命中卡片或仅 1 条且非明确勾选单条，检查整页正文是否含多条公开号记录
    if (dedup.size <= 1 && selectionMode !== "checked" && doc.body) {
      const multi = extractMultipleFromRawText(elementText(doc.body), url);
      if (multi.length >= 2) {
        return {
          patents: multi,
          selectionMode: "visible",
          pageUrl: url
        };
      }
    }

    if (dedup.size === 0 && doc.body) {
      const detail = extractSingleContainer(doc.body, url);
      if (detail) {
        const key = canonicalPatentKey(detail.patent_number) || detail.patent_number;
        if (key) dedup.set(key, detail);
        selectionMode = "detail";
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
    extractDistinctPubNumbers,
    extractDistinctAppNumbers,
    countDistinctPatentKeys,
    isSinglePatentCardText,
    isMultiPatentContainerText,
    isCheckboxChecked,
    cleanDate,
    splitIpcCodes,
    collectDrawingImages,
    extractFromLabeledText,
    extractMultipleFromRawText,
    extractPatentsFromDocument
  };

  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  }
  if (globalScope) {
    globalScope.InnoForgeExtractor = api;
  }
})(typeof window !== "undefined" ? window : globalThis);
