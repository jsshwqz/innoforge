use std::fs;
use std::path::Path;

#[test]
fn templates_do_not_allow_dangerous_dompurify_events_or_duplicate_escape_html() {
    let templates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let entries = fs::read_dir(&templates_dir).expect("read templates dir");

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("html") {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let content = fs::read_to_string(&path).expect("read template");

        for line in content.lines() {
            if line.contains("DOMPurify.setConfig") || line.contains("ADD_ATTR") {
                for dangerous in [
                    "'onload'",
                    "\"onload\"",
                    "'onfocus'",
                    "\"onfocus\"",
                    "'onblur'",
                    "\"onblur\"",
                ] {
                    assert!(
                        !line.contains(dangerous),
                        "template {name} must not allow {dangerous} in DOMPurify config: {line}"
                    );
                }
            }
        }

        let escape_defs = content.matches("function escapeHtml(").count();
        assert!(
            escape_defs <= 1,
            "template {name} defines `function escapeHtml(` {escape_defs} times; duplicate definition overrides quote escaping"
        );
    }
}

#[test]
fn templates_enforce_specific_xss_and_redirect_guards() {
    let templates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");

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
