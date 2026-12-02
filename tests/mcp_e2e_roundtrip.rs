//! End-to-end roundtrip integration test for `innoforge-mcp` (issue #67 P2.6).
//!
//! Spawns a real `innoforge-server` on an OS-assigned free port and a real
//! `innoforge-mcp` child process connected over stdio JSON-RPC 2.0, then
//! exercises `initialize`, `notifications/initialized`, `tools/list`, and
//! `tools/call` (`patent_search`) against the live server before cleanly
//! closing stdin and waiting for the child to exit.

mod common;

use common::spawn_test_server_on_free_port;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

struct ChildGuard(Option<Child>);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn send_json_line(stdin: &mut impl Write, payload: &Value) {
    let line = serde_json::to_string(payload).expect("serialize JSON-RPC request");
    writeln!(stdin, "{}", line).expect("write JSON-RPC line to mcp stdin");
    stdin.flush().expect("flush mcp stdin");
}

fn read_json_line(reader: &mut BufReader<impl std::io::Read>) -> Value {
    let mut line = String::new();
    let n = reader
        .read_line(&mut line)
        .expect("read JSON-RPC line from mcp stdout");
    assert!(n > 0, "unexpected EOF reading from innoforge-mcp stdout");
    serde_json::from_str(line.trim()).expect("parse JSON-RPC response from mcp stdout")
}

#[test]
fn mcp_e2e_stdio_roundtrip() {
    let server = spawn_test_server_on_free_port(&[]);
    let base_url = format!("http://127.0.0.1:{}", server.port);

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_innoforge-mcp"));
    cmd.env("INNOFORGE_MCP_BASE_URL", &base_url)
        .env("INNOFORGE_PORT", server.port.to_string())
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("http_proxy")
        .env_remove("https_proxy")
        .env_remove("all_proxy")
        .env_remove("no_proxy")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());

    let mut child = cmd.spawn().expect("spawn innoforge-mcp");
    let mut stdin = child.stdin.take().expect("take mcp stdin");
    let stdout = child.stdout.take().expect("take mcp stdout");
    let mut guard = ChildGuard(Some(child));
    let mut reader = BufReader::new(stdout);

    // 1. initialize
    send_json_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {
                    "name": "mcp-e2e-roundtrip",
                    "version": "0.1.0"
                }
            }
        }),
    );
    let init_resp = read_json_line(&mut reader);
    assert_eq!(init_resp["jsonrpc"], "2.0");
    assert_eq!(init_resp["id"], 1);
    assert!(
        init_resp["result"]["protocolVersion"].as_str().is_some(),
        "initialize must return protocolVersion: {}",
        init_resp
    );
    assert_eq!(init_resp["result"]["serverInfo"]["name"], "innoforge-mcp");
    assert!(
        init_resp["result"]["serverInfo"]["version"]
            .as_str()
            .is_some(),
        "initialize must return serverInfo.version: {}",
        init_resp
    );

    // 2. notifications/initialized (notification: no response)
    send_json_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }),
    );

    // 3. tools/list
    send_json_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list"
        }),
    );
    let list_resp = read_json_line(&mut reader);
    assert_eq!(list_resp["jsonrpc"], "2.0");
    assert_eq!(list_resp["id"], 2);
    let tools = list_resp["result"]["tools"]
        .as_array()
        .expect("tools/list must return result.tools array");
    assert!(!tools.is_empty(), "tools/list must not be empty");
    assert!(
        tools
            .iter()
            .any(|t| t["name"].as_str() == Some("patent_search")),
        "tools/list must include patent_search: {:?}",
        tools
    );

    // 4. tools/call (patent_search — local SQLite FTS5 search, no external AI needed)
    send_json_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "patent_search",
                "arguments": {
                    "query": "solid state battery",
                    "page": 1
                }
            }
        }),
    );
    let call_resp = read_json_line(&mut reader);
    assert_eq!(call_resp["jsonrpc"], "2.0");
    assert_eq!(call_resp["id"], 3);
    assert!(
        call_resp.get("error").is_none(),
        "tools/call must not return JSON-RPC error: {}",
        call_resp
    );
    assert!(
        call_resp["result"].get("isError").is_none(),
        "tools/call must not return tool error: {}",
        call_resp
    );
    let content = call_resp["result"]["content"]
        .as_array()
        .expect("tools/call must return result.content array");
    assert!(!content.is_empty(), "tools/call content must not be empty");
    assert_eq!(content[0]["type"], "text");
    let text = content[0]["text"]
        .as_str()
        .expect("tools/call content[0].text must be string");
    assert!(
        text.contains("Found"),
        "expected patent_search output to contain 'Found', got: {}",
        text
    );

    // 5. Close stdin and wait for clean exit
    drop(stdin);
    drop(reader);
    let mut child = guard.0.take().expect("mcp child still present");
    let status = child.wait().expect("wait for innoforge-mcp exit");
    assert!(
        status.success(),
        "innoforge-mcp should exit cleanly on stdin EOF, got: {}",
        status
    );
}

#[test]
fn mcp_e2e_detail_compare_idea_and_bearer_auth_work() {
    use std::io::{Read as _, Write as _};

    // Mock AI backend using port_alloc::bind_stub_on_free_port so ports never race
    let (ai_listener, ai_port) = common::bind_stub_on_free_port();
    std::thread::spawn(move || {
        while let Ok((mut stream, _)) = ai_listener.accept() {
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf);
            let body = r#"{"choices":[{"message":{"role":"assistant","content":"MCP_COMPARE_OK: 技术方案差异显著"}}]}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let access_token = "mcp-e2e-token-9988";
    let home = common::fresh_db_dir();
    let server_port = common::free_port();
    let mut server_cmd = Command::new(env!("CARGO_BIN_EXE_innoforge-server"));
    server_cmd.current_dir(home.path()).env_clear();
    for key in [
        "PATH",
        "SystemRoot",
        "TEMP",
        "TMP",
        "HOME",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
    ] {
        if let Ok(v) = std::env::var(key) {
            server_cmd.env(key, v);
        }
    }
    server_cmd
        .env("INNOFORGE_PORT", server_port.to_string())
        .env("INNOFORGE_NO_OPEN", "1")
        .env("INNOFORGE_HOME", home.path().to_str().unwrap())
        .env("INNOFORGE_ACCESS_TOKEN", access_token)
        .env("AI_BASE_URL", format!("http://127.0.0.1:{ai_port}"))
        .env("AI_API_KEY", "k-mock-mcp")
        .env("AI_MODEL", "mock-model");
    let server_child = server_cmd.spawn().expect("spawn token-protected server");
    let _server_guard = ChildGuard(Some(server_child));

    let base_url = format!("http://127.0.0.1:{server_port}");
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .expect("http client");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let mut ready = false;
    while std::time::Instant::now() < deadline {
        if let Ok(resp) = client
            .get(format!("{base_url}/api/version"))
            .header("X-InnoForge-Token", access_token)
            .send()
        {
            if resp.status().is_success() {
                ready = true;
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    assert!(
        ready,
        "token-protected server did not become ready on {base_url}"
    );
    let p1 = innoforge::patent::Patent {
        id: "mcp-pat-1".to_string(),
        patent_number: "CN9920260001A".to_string(),
        title: "复合微通道双面散热器".to_string(),
        abstract_text: "一种面向功率模块的双面微通道液冷散热结构。".to_string(),
        claims: "1. 一种双面散热器，包括铜基板与微通道流道。".to_string(),
        applicant: "测试机电研究院".to_string(),
        country: "CN".to_string(),
        ..Default::default()
    };
    let p2 = innoforge::patent::Patent {
        id: "mcp-pat-2".to_string(),
        patent_number: "CN9920260002A".to_string(),
        title: "浸没式相变均温模块".to_string(),
        abstract_text: "利用沸腾相变提高高热流密度均温性能。".to_string(),
        claims: "1. 一种相变均温腔体。".to_string(),
        applicant: "测试热管理所".to_string(),
        country: "CN".to_string(),
        ..Default::default()
    };
    let seed_resp = client
        .post(format!("{base_url}/api/patents/import"))
        .header("X-InnoForge-Token", access_token)
        .json(&json!({ "patents": [p1, p2] }))
        .send()
        .expect("import seed patents");
    assert!(seed_resp.status().is_success(), "import seed failed");

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_innoforge-mcp"));
    cmd.env("INNOFORGE_MCP_BASE_URL", &base_url)
        .env("INNOFORGE_PORT", server_port.to_string())
        .env("INNOFORGE_ACCESS_TOKEN", access_token)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());

    let mut child = cmd.spawn().expect("spawn innoforge-mcp with token");
    let mut stdin = child.stdin.take().expect("mcp stdin");
    let stdout = child.stdout.take().expect("mcp stdout");
    let mut guard = ChildGuard(Some(child));
    let mut reader = BufReader::new(stdout);

    send_json_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "mcp-e2e-auth", "version": "0.1.0" }
            }
        }),
    );
    let _ = read_json_line(&mut reader);
    send_json_line(
        &mut stdin,
        &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    );

    // 1) patent_detail must return seeded patent fields (not Not found) with Bearer token auth
    send_json_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "patent_detail",
                "arguments": { "id": "CN9920260001A" }
            }
        }),
    );
    let detail_resp = read_json_line(&mut reader);
    let detail_text = detail_resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("");
    assert!(
        detail_text.contains("复合微通道双面散热器") && !detail_text.contains("Not found"),
        "patent_detail must return real metadata: {detail_text}"
    );

    // 2) patent_compare must send patent_id1/patent_id2 and complete via mock AI
    send_json_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "patent_compare",
                "arguments": {
                    "patent_id_1": "mcp-pat-1",
                    "patent_id_2": "mcp-pat-2"
                }
            }
        }),
    );
    let compare_resp = read_json_line(&mut reader);
    let compare_text = compare_resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("");
    assert!(
        compare_text.contains("MCP_COMPARE_OK"),
        "patent_compare must succeed with backend contract: {compare_text}"
    );

    // 3) idea_validate must return concrete Idea ID
    send_json_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "idea_validate",
                "arguments": {
                    "title": "微通道相变耦合散热",
                    "description": "将微通道液冷与相变均温板耦合以降低热点温差"
                }
            }
        }),
    );
    let idea_resp = read_json_line(&mut reader);
    let idea_text = idea_resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("");
    assert!(
        idea_text.contains("ID: ") && idea_text.contains("Status: ok"),
        "idea_validate must return ID and status: {idea_text}"
    );

    drop(stdin);
    drop(reader);
    let mut child = guard.0.take().expect("mcp child");
    assert!(child.wait().expect("wait mcp exit").success());
}
