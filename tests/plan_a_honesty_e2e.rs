//! Plan A (v0.9.100) 真实 HTTP 服务进程端到端诚实性与真实交付测试。
//! 使用隔离临时 `INNOFORGE_HOME` 与空闲端口启动真实 `innoforge-server`：
//! 1. 非控制类化学项目导出的归档 ZIP 不含 `FB_ClosedLoopControl`，SVG 明确标记【待实测 / 未执行仿真】；
//! 2. 非法 CSV 实测表返回 HTTP 400，合法 CSV 返回 201 + `[Exp:...]` 锚点与真实 SVG 曲线，
//!    并真实嵌入 `GET /api/ideas/:id/paper/latex-bundle`；
//! 3. `POST /api/ideas/:id/fto/adopt-design-around` 真实落库并在 `GET /api/idea/:id/research-state` 回显；
//! 4. `POST /api/oa/:case_id/export/docx` 返回包含 `<w:trackRevisions/>`、`<w:del>/<w:delText>` 与 `<w:ins>` 的标准 `.docx`；
//! 5. `GET /api/idea/:id/kernel-report` 在未跑流程时诚实返回 `no_snapshot`（不伪装通过）。

mod common;

use common::spawn_test_server_on_free_port;
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::io::{Cursor, Read};
use std::time::Duration;
use zip::ZipArchive;

#[test]
fn plan_a_real_server_end_to_end_honesty_experiments_fto_and_track_changes() {
    let server = spawn_test_server_on_free_port(&[]);
    let base = format!("http://127.0.0.1:{}", server.port);
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .build()
        .expect("build client");

    // 1. 创建非控制类化学项目
    let submit_resp = client
        .post(format!("{base}/api/idea/submit"))
        .json(&json!({
            "title": "硫化物固态电解质界面稳定性配方研究",
            "description": "通过卤化物包覆抑制界面副反应，不含任何机械阀或 PID 控制器。"
        }))
        .send()
        .expect("submit idea");
    assert!(submit_resp.status().is_success());
    let submit_json: Value = submit_resp.json().expect("submit json");
    let idea_id = submit_json["id"].as_str().expect("idea id").to_string();

    // 未跑流水线时诚实返回 no_snapshot
    let kr_json: Value = client
        .get(format!("{base}/api/idea/{idea_id}/kernel-report"))
        .send()
        .expect("kernel-report")
        .json()
        .expect("kr json");
    assert_eq!(kr_json["status"], "no_snapshot");

    // 2. 无实测数据时，归档 ZIP 不得伪造 ST 控制块或假 PID 阶跃曲线
    let zip_bytes = client
        .get(format!("{base}/api/ideas/{idea_id}/archive/zip"))
        .send()
        .expect("archive zip")
        .bytes()
        .expect("zip bytes");
    let mut zip_arch = ZipArchive::new(Cursor::new(zip_bytes)).expect("open zip");
    let mut entry_names = Vec::new();
    for i in 0..zip_arch.len() {
        entry_names.push(zip_arch.by_index(i).expect("entry").name().to_string());
    }
    assert!(
        !entry_names
            .iter()
            .any(|n| n.contains("FB_ClosedLoopControl")),
        "非控制化学项目绝不可塞入假 ST 控制块: {entry_names:?}"
    );
    let mut svg_before = String::new();
    zip_arch
        .by_name("05_IP_and_Paper/figures/simulation_curve.svg")
        .expect("svg entry")
        .read_to_string(&mut svg_before)
        .expect("read svg");
    assert!(
        svg_before.contains("【待实测 / 未执行仿真】"),
        "无实验数据时 SVG 必须诚实标注未执行仿真: {svg_before}"
    );

    // 3. 负面校验：非数值 CSV 必须 400
    let bad_csv_resp = client
        .post(format!("{base}/api/ideas/{idea_id}/experiments"))
        .json(&json!({
            "title": "坏表",
            "format": "csv",
            "raw_data": "a,b\n1,not_a_num\n2,3"
        }))
        .send()
        .expect("bad csv");
    assert_eq!(bad_csv_resp.status().as_u16(), 400);

    // 4. 上传真实 CSV 后，SVG 真实切换并嵌入 LaTeX 包
    let good_csv_resp = client
        .post(format!("{base}/api/ideas/{idea_id}/experiments"))
        .json(&json!({
            "title": "循环容量保持测试",
            "format": "csv",
            "raw_data": "cycle,capacity_pct,impedance_ohm\n1,100.0,12.5\n50,96.4,15.2\n100,93.1,18.0"
        }))
        .send()
        .expect("good csv");
    assert_eq!(good_csv_resp.status().as_u16(), 201);
    let exp_json: Value = good_csv_resp.json().expect("exp json");
    let exp_id = exp_json["experiment"]["id"].as_str().expect("exp id");
    let anchor = exp_json["experiment"]["anchor"].as_str().expect("anchor");
    assert!(
        anchor.starts_with("[Exp:"),
        "expected [Exp:...] anchor: {anchor}"
    );

    let svg_resp = client
        .get(format!(
            "{base}/api/ideas/{idea_id}/experiments/{exp_id}/svg"
        ))
        .send()
        .expect("svg route");
    assert!(svg_resp.status().is_success());
    let direct_svg = svg_resp.text().expect("svg text");
    assert!(direct_svg.contains(anchor) && direct_svg.contains("capacity_pct"));

    let latex_bytes = client
        .get(format!("{base}/api/ideas/{idea_id}/paper/latex-bundle"))
        .send()
        .expect("latex bundle")
        .bytes()
        .expect("latex bytes");
    let mut latex_arch = ZipArchive::new(Cursor::new(latex_bytes)).expect("open latex zip");
    let mut exp_svg = String::new();
    latex_arch
        .by_name("figures/simulation_curve.svg")
        .expect("svg")
        .read_to_string(&mut exp_svg)
        .expect("read svg");
    assert!(
        exp_svg.contains(anchor) && exp_svg.contains("capacity_pct"),
        "LaTeX 包 SVG 必须嵌入真实 [Exp:...] 曲线: {exp_svg}"
    );

    // 5. FTO 采纳规避方案持久化到 research_states.excluded_paths
    let adopt_resp = client
        .post(format!(
            "{base}/api/ideas/{idea_id}/fto/adopt-design-around"
        ))
        .json(&json!({
            "patent_number": "CN990001011A",
            "title": "方案 A（组分/配比替代）",
            "approach": "采用氟化物改性层替代氯化物路径"
        }))
        .send()
        .expect("adopt fto");
    assert!(adopt_resp.status().is_success());
    let rs_json: Value = client
        .get(format!("{base}/api/idea/{idea_id}/research-state"))
        .send()
        .expect("research state")
        .json()
        .expect("rs json");
    let excl = rs_json["research_state"]["excluded_paths"]
        .as_array()
        .expect("excluded_paths array");
    assert!(
        excl.iter()
            .any(|v| v.as_str().unwrap_or("").contains("CN990001011A")),
        "采纳规避方案必须真实落库并在 research-state 回显: {excl:?}"
    );

    // 6. FTO 零相关专利时诚实返回空列表（不再抓最近 20 件无关专利）
    let fto_json: Value = client
        .post(format!("{base}/api/ideas/{idea_id}/fto-scan"))
        .send()
        .expect("fto scan")
        .json()
        .expect("fto json");
    assert_eq!(fto_json["scanned_count"], 0);
    assert!(fto_json["summary"]
        .as_str()
        .unwrap_or("")
        .contains("未检索到"));

    // 7. POST /api/oa/:case_id/export/docx 输出原生 Word Track Changes
    let docx_bytes = client
        .post(format!("{base}/api/oa/CN990001012A/export/docx"))
        .json(&json!({
            "old_claims": "1. 一种固态电池，包括未包覆的硫化物电解质。",
            "new_claims": "1. 一种固态电池，包括卤化物包覆的硫化物电解质。",
            "anchor_note": "[0018]",
            "statement": "### 修改说明\n依据 **[0018]** 增加包覆限定。"
        }))
        .send()
        .expect("oa docx")
        .bytes()
        .expect("docx bytes");
    let mut docx_arch = ZipArchive::new(Cursor::new(docx_bytes)).expect("open docx");
    let mut settings_xml = String::new();
    docx_arch
        .by_name("word/settings.xml")
        .expect("settings.xml")
        .read_to_string(&mut settings_xml)
        .expect("read settings");
    let mut doc_xml = String::new();
    docx_arch
        .by_name("word/document.xml")
        .expect("document.xml")
        .read_to_string(&mut doc_xml)
        .expect("read xml");
    assert!(settings_xml.contains("<w:trackRevisions/>"));
    assert!(doc_xml.contains("<w:del ") && doc_xml.contains("<w:delText"));
    assert!(doc_xml.contains("<w:ins "));
    assert!(doc_xml.contains("权利要求书替换页"));
}
