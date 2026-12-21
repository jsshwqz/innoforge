# InnoForge 归档避坑条目（v0.9.98 瘦身迁出）

> 本文归档自 `docs/errors.md`，所涉规则均已转为机器守卫或长期稳定实现，留档供回溯；当前 Top-15 活索引见 [`docs/errors.md`](../errors.md)。

### 原 #6. [2026-11-06] 驳回决定首页勾选表法条误收陷阱（#71）
- **现象与根因**：驳回决定首页印有全部候选法条勾选表，简单正则会把未勾选的 15+ 条法条全部当成审查依据。
- **防再犯铁律**：提取法律依据必须区分「模板泛指（无具体权利要求编号）」与「实际特指认定（点名权利要求 X-Y 不具备……）」，由 `legal_basis_ignores_rejection_form_checklist` 双向负控守卫。

### 原 #8. [2026-11-05] 模板内联 JS 暂时性死区（TDZ）与函数丢失陷阱（#67）
- **现象与根因**：在 `const/let` 声明前引用变量，或重构 HTML 时漏掉 `on*` 绑定函数，`node --check` 静态语法检查无法发现运行时 TDZ。
- **防再犯铁律**：改 `templates/*.html` 或 `static/*.js` 必跑 `node scripts/check_html_functions.mjs` 与 `npx eslint static/i18n.js`，并在真实浏览器/隔离端口走通渲染路径。

### 原 #13. [2026-11-09] SQLite 日期统计跨午夜 UTC × 本地时区错位陷阱（#77）
- **现象与根因**：时间戳以 UTC RFC3339 写入，查询用 `date('now', 'localtime')` 对比未换算列，导致每天 00:00~08:00 统计窗口错位 8 小时。
- **防再犯铁律**：凡「今日/本月」SQL 统计，列侧与当前时间侧必须同为本地时区：`date(timestamp, 'localtime') = date('now', 'localtime')`。

### 原 #14. [2026-07-13] UTF-8 多字节字符裸字节切片 `&s[..n]` 崩溃陷阱（#73）
- **现象与根因**：对含中文的 `&str` 直接写 `&s[..n]` 或 `&s[mid..]`，当字节下标落在 3 字节汉字内部时直接 `panic`。
- **防再犯铁律**：全仓严禁裸字节切片，统一用 `safe_truncate` / `safe_truncate_chars` / `.chars().take(N)`（由 `tests/no_unsafe_byte_slice.rs` 静态守卫强制拦截）。
