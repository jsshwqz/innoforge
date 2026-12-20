use std::fs;
use std::path::Path;

#[test]
fn templates_do_not_allow_dangerous_dompurify_events_or_duplicate_escape_html() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let templates_dir = manifest_dir.join("templates");
    let entries = fs::read_dir(&templates_dir).expect("read templates dir");

    let mut targets = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("html") {
            targets.push(path);
        }
    }
    targets.push(manifest_dir.join("static/i18n.js"));

    for path in targets {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let content = fs::read_to_string(&path).expect("read target file");

        for line in content.lines() {
            assert!(
                !line.contains("DOMPurify.setConfig"),
                "file {name} must not call DOMPurify.setConfig (sets sticky global flag that disables per-call FORBID_ATTR): {line}"
            );
            if line.contains("ADD_ATTR") {
                for dangerous in [
                    "'onclick'",
                    "\"onclick\"",
                    "'onkeydown'",
                    "\"onkeydown\"",
                    "'onchange'",
                    "\"onchange\"",
                    "'oninput'",
                    "\"oninput\"",
                    "'onmouseover'",
                    "\"onmouseover\"",
                    "'onmouseenter'",
                    "\"onmouseenter\"",
                    "'onmouseleave'",
                    "\"onmouseleave\"",
                    "'onload'",
                    "\"onload\"",
                    "'onfocus'",
                    "\"onfocus\"",
                    "'onblur'",
                    "\"onblur\"",
                    "'onerror'",
                    "\"onerror\"",
                ] {
                    assert!(
                        !line.contains(dangerous),
                        "file {name} must not allow {dangerous} in DOMPurify config: {line}"
                    );
                }
            }
        }

        if name.ends_with(".html") {
            let escape_defs = content.matches("function escapeHtml(").count();
            assert!(
                escape_defs <= 1,
                "template {name} defines `function escapeHtml(` {escape_defs} times; duplicate definition overrides quote escaping"
            );
        }
    }
}

#[test]
fn templates_enforce_specific_xss_and_redirect_guards() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let templates_dir = manifest_dir.join("templates");

    let idea = fs::read_to_string(templates_dir.join("idea.html")).expect("read idea.html");
    assert!(
        idea.contains("function showConfirmDialog(message)")
            && idea.contains("p.appendChild(document.createTextNode("),
        "idea.html showConfirmDialog must construct message via text nodes"
    );
    assert!(
        idea.contains("var rawHtml = esc(md)") && idea.contains("DOMPurify.sanitize(rawHtml"),
        "idea.html openReport must escape markdown and sanitize HTML via DOMPurify"
    );

    let oa = fs::read_to_string(templates_dir.join("office_action_response.html"))
        .expect("read office_action_response.html");
    assert!(
        oa.contains("function showConfirmDialog(message)")
            && !oa.contains("'<p>' + message.replace("),
        "office_action_response.html showConfirmDialog must not interpolate raw message into innerHTML"
    );
    assert!(
        !oa.contains("DOMPurify.sanitize(ev.source")
            && !oa.contains("DOMPurify.sanitize(ev.content")
            && !oa.contains("DOMPurify.sanitize(w)"),
        "office_action_response.html must escape weak_points and evidence fields before inserting HTML"
    );

    let detail = fs::read_to_string(templates_dir.join("patent_detail.html"))
        .expect("read patent_detail.html");
    assert!(
        !detail.contains("setAttribute('onclick'"),
        "patent_detail.html must not build inline onclick handlers via setAttribute"
    );
    assert!(
        !detail.contains("onclick=\"window.open('/api/patent/pdf/{{id}}'")
            && !detail
                .contains("onclick=\"window.location.href='/compare?patent={{patent_number}}"),
        "patent_detail.html header buttons must not interpolate template vars into inline onclick"
    );
    assert!(
        detail.contains("function isSafeImageUrl(url)")
            && detail.contains("data:image\\/(?:png|jpeg|jpg|webp|gif);base64,"),
        "patent_detail.html must strictly validate bitmap data URIs in renderImages"
    );

    let search = fs::read_to_string(templates_dir.join("search.html")).expect("read search.html");
    assert!(
        !search.contains("onclick=\"useHistoryEncoded("),
        "search.html renderHistory must not interpolate history query into onclick attribute"
    );

    let settings =
        fs::read_to_string(templates_dir.join("settings.html")).expect("read settings.html");
    assert!(
        settings.contains("function isSafeReturnUrl(url)")
            && settings.contains("if (isSafeReturnUrl(returnUrl))"),
        "settings.html goBack must validate returnUrl via isSafeReturnUrl"
    );
}
