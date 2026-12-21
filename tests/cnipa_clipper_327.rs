//! #327 国知局收录插件回归测试的 Rust 包装：运行 tests/cnipa_clipper_327.mjs。

use std::process::Command;

#[test]
fn cnipa_clipper_regression_via_node() {
    let node_check = Command::new("node").arg("--version").output();
    if node_check
        .as_ref()
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        eprintln!("node not available, skipping cnipa clipper test for #327");
        return;
    }

    let output = Command::new("node")
        .arg("tests/cnipa_clipper_327.mjs")
        .output()
        .expect("failed to run cnipa_clipper_327.mjs");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    println!("stdout:\n{}", stdout);
    if !stderr.trim().is_empty() {
        println!("stderr:\n{}", stderr);
    }

    assert!(
        output.status.success(),
        "国知局插件回归测试未通过（#327）——详见上方输出"
    );
    assert!(
        stdout.contains("cnipa clipper check PASSED"),
        "输出必须含 PASSED 标记"
    );
}
