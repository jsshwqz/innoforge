//! 反假闭环 / 反假数据 / 反半接线机器守卫（Plan A / v0.9.100 永久防再犯门禁）。
//! 覆盖 2026-11-18~19 冲刺与历史基线中发现的 7 类典型假实现模式，并自带负控自证。

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("failed to read {rel}: {e}"))
}

fn prod_code_before_tests(src: &str) -> String {
    src.split("#[cfg(test)]").next().unwrap_or(src).to_string()
}

fn scan_rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            scan_rs_files(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

fn has_empty_chunk_index_call(src: &str) -> bool {
    src.contains("verify_anchors(") && src.contains("ChunkIndex::new()")
}

fn has_unconditional_fake_adopt(template_html: &str) -> bool {
    if !template_html.contains("已采纳") {
        return false;
    }
    !template_html.contains("/fto/adopt-design-around")
}

#[test]
fn guard_negative_controls_catch_planted_violations() {
    assert!(has_empty_chunk_index_call(
        "verify_anchors(&text, &ChunkIndex::new())"
    ));
    assert!(has_unconditional_fake_adopt(
        "adoptBtn.addEventListener('click', () => { adoptBtn.textContent = '✅ 已采纳'; });"
    ));
    assert!(!has_unconditional_fake_adopt(
        "fetch('/api/ideas/x/fto/adopt-design-around'); btn.textContent = '✅ 已采纳';"
    ));
}

#[test]
fn guard_no_empty_chunk_index_or_fake_calibration_or_unguarded_python() {
    let oa_core = prod_code_before_tests(&read("src/routes/oa_core.rs"));
    assert!(
        !has_empty_chunk_index_call(&oa_core),
        "src/routes/oa_core.rs 不得把空 ChunkIndex::new() 传入 verify_anchors"
    );

    for rel in [
        "src/routes/idea_reports.rs",
        "src/pipeline/steps/deliverables.rs",
    ] {
        let body = prod_code_before_tests(&read(rel));
        assert!(
            !body.contains("default_calibration_table("),
            "{rel} 生产路径严禁无条件注入 default_calibration_table() 假仿真数据"
        );
    }

    let idea_reports = prod_code_before_tests(&read("src/routes/idea_reports.rs"));
    assert!(
        !idea_reports.contains("list_recent_patent_ids("),
        "FTO 扫描严禁在零相关结果时兜底抓取最近入库的无关专利"
    );

    let mut rs_files = Vec::new();
    scan_rs_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut rs_files,
    );
    for path in rs_files {
        let rel = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "src/experiment/sandbox.rs" || rel.starts_with("src/bin/") {
            continue;
        }
        let body = prod_code_before_tests(&fs::read_to_string(&path).unwrap_or_default());
        assert!(
            !body.contains("Command::new(\"python3\")"),
            "{rel} 生产路径严禁绕过 src/experiment/sandbox.rs 裸调 Command::new(\"python3\")"
        );
    }
}

#[test]
fn guard_no_prompt_fabrication_mechanical_fto_or_fake_ui_wiring() {
    let adversarial = prod_code_before_tests(&read("src/ai/adversarial.rs"));
    assert!(
        !adversarial.contains("在XXX复审案中"),
        "adversarial.rs 严禁引导大模型编造复审案号"
    );
    assert!(
        adversarial.contains("<user_input>"),
        "adversarial.rs 必须使用 <user_input> 隔离不可信输入"
    );

    let fto = prod_code_before_tests(&read("src/ai/fto_scanner.rs"));
    assert!(
        !fto.contains("凸轮-连杆") && !fto.contains("刚性直驱"),
        "fto_scanner.rs 严禁硬编码机械连杆模板"
    );

    let oa_assist = prod_code_before_tests(&read("src/routes/oa_assist.rs"));
    assert!(
        oa_assist.contains("p.claims") && oa_assist.contains("p.description"),
        "api_ai_oa_fetch_refs 必须返回完整 claims 与 description"
    );

    let oa_tpl = read("templates/office_action_response.html");
    assert!(
        !oa_tpl.contains("/export/docx?new_claims="),
        "office_action_response.html 严禁把权利要求拼入 GET URL 导出"
    );
    assert!(
        oa_tpl.contains("claims-editor") && oa_tpl.contains("_generatedResponseText"),
        "exportOaWordKit 必须同时发送修改后权利要求与意见陈述书正文"
    );

    let idea_tpl = read("templates/idea.html");
    assert!(
        !has_unconditional_fake_adopt(&idea_tpl),
        "idea.html FTO 采纳按钮必须调用真实后端持久化接口"
    );
}
