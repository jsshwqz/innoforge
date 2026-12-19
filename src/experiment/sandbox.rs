//! 沙箱执行器 / Sandbox runner
//!
//! 在隔离的子进程中执行验证脚本，捕获输出，强制超时。
//! 临时文件统一放在 data/runtime-temp 下（不污染系统临时目录）。
//! 超时通过 tokio::time::timeout 实现，超时后子进程自动终止。

use crate::ai::client::safe_truncate;
use crate::common::new_temp_file;
use crate::experiment::types::ExperimentSpec;
use crate::pipeline::context::ExperimentResult;
use anyhow::Result;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt;
use tokio::process::Command as AsyncCommand;

/// 最大超时上限（防止 timeout_secs 被设为过大）
const MAX_TIMEOUT_SECS: u64 = 300;
/// 子进程单路标准流（stdout / stderr）读取上限（1 MiB），防止恶意/死循环输出撑爆内存
const MAX_SANDBOX_OUTPUT_BYTES: usize = 1024 * 1024;
/// 允许透传给宿主机实验子进程的最小安全环境变量白名单（严禁透传 AI_API_KEY / INNOFORGE_ACCESS_TOKEN 等密钥）
const SANDBOX_ENV_WHITELIST: &[&str] = &[
    "PATH",
    "SYSTEMROOT",
    "COMSPEC",
    "PATHEXT",
    "WINDIR",
    "TMP",
    "TEMP",
    "TMPDIR",
    "HOME",
    "USERPROFILE",
    "LANG",
    "LC_ALL",
    // 工具链定位变量：自定义 RUSTUP_HOME/CARGO_HOME（容器 /opt/rustup、D 盘工具链）下
    // rustc（rustup 代理）必须能找到已安装工具链，否则测试会并发联网重装/超时。
    // 白名单仅含路径类变量，严禁任何 *KEY* / *TOKEN* / *SECRET*（见守卫测试）。
    "RUSTUP_HOME",
    "CARGO_HOME",
    "RUSTUP_TOOLCHAIN",
    // Windows 下 Python / rustc 定位用户级运行时所需的非密钥路径变量
    "APPDATA",
    "LOCALAPPDATA",
    "ProgramData",
    "SystemDrive",
];

fn effective_timeout_secs(requested: u64) -> u64 {
    requested.clamp(10, MAX_TIMEOUT_SECS)
}

fn apply_sandbox_env(cmd: &mut AsyncCommand) {
    cmd.env_clear();
    for &key in SANDBOX_ENV_WHITELIST {
        if let Some(val) = std::env::var_os(key) {
            cmd.env(key, val);
        }
    }
    cmd.env("PYTHONIOENCODING", "utf-8");
    cmd.env("PYTHONDONTWRITEBYTECODE", "1");
}

struct TempCleanupGuard {
    paths: Vec<PathBuf>,
}

impl TempCleanupGuard {
    fn new(paths: Vec<PathBuf>) -> Self {
        Self { paths }
    }
}

impl Drop for TempCleanupGuard {
    fn drop(&mut self) {
        for path in &self.paths {
            let meta = std::fs::symlink_metadata(path);
            match meta {
                Ok(m) if m.is_dir() => {
                    let _ = std::fs::remove_dir_all(path);
                }
                Ok(_) => {
                    let _ = std::fs::remove_file(path);
                }
                Err(_) => {}
            }
        }
    }
}

async fn read_pipe_bounded<R: tokio::io::AsyncRead + Unpin>(
    pipe: Option<R>,
    max_bytes: usize,
) -> std::io::Result<Vec<u8>> {
    let Some(reader) = pipe else {
        return Ok(Vec::new());
    };
    let mut buf = Vec::new();
    let mut limited = reader.take(max_bytes as u64);
    limited.read_to_end(&mut buf).await?;
    // 读满上限后必须继续把剩余流排空到 sink：直接 drop 读端会让仍在输出的子进程收到
    // SIGPIPE / BrokenPipeError 中途崩溃，结果变成“截断即失败”而非保留前 N 字节正常跑完。
    let mut rest = limited.into_inner();
    let mut sink = tokio::io::sink();
    tokio::io::copy(&mut rest, &mut sink).await?;
    Ok(buf)
}

async fn run_command_bounded(
    mut cmd: AsyncCommand,
    max_bytes: usize,
) -> std::io::Result<std::process::Output> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let (out_res, err_res, status_res) = tokio::join!(
        read_pipe_bounded(stdout, max_bytes),
        read_pipe_bounded(stderr, max_bytes),
        child.wait(),
    );
    Ok(std::process::Output {
        status: status_res?,
        stdout: out_res?,
        stderr: err_res?,
    })
}

/// 检查是否显式允许在宿主机直接执行 AI 生成的实验脚本（默认关闭，防任意代码执行）。
pub fn host_exec_allowed() -> bool {
    std::env::var("INNOFORGE_ALLOW_HOST_EXEC")
        .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
}

/// 带显式执行策略的实验运行入口（默认受 `INNOFORGE_ALLOW_HOST_EXEC` 安全门禁保护）。
pub async fn run_experiment_with_policy(
    spec: &ExperimentSpec,
    allow_host_exec: bool,
) -> Result<ExperimentResult> {
    let start = Instant::now();

    let script_id = uuid::Uuid::new_v4().to_string();

    let ext = match spec.language.as_str() {
        "rust" => "rs",
        _ => "py",
    };

    if !allow_host_exec {
        return Ok(ExperimentResult {
            script_path: format!("exp_{}.{}", script_id, ext),
            language: spec.language.clone(),
            exit_code: -2,
            stdout: String::new(),
            stderr: "安全门禁已拦截：默认禁止在宿主机直接执行 AI 生成脚本。请人工审阅脚本内容后设置环境变量 INNOFORGE_ALLOW_HOST_EXEC=1 再执行。".to_string(),
            metrics: serde_json::Value::Null,
            duration_ms: start.elapsed().as_millis() as u64,
            success: false,
        });
    }

    // 只有通过 allow_host_exec 安全门禁后才探测解释器（异步探测，避免在 Tokio 工作线程跑同步 Command）
    let interpreter = if ext == "py" {
        find_python().await
    } else {
        "rustc".to_string()
    };

    // 使用项目专属临时目录 + UUID 文件名；工作目录也独立隔离（默认继承仓库根目录会污染工作区）
    let script_path = new_temp_file("exp", ext)?;
    // project_temp_dir() 是相对路径（data/runtime-temp），设置独立 current_dir 后必须先把脚本路径绝对化
    let script_path = std::fs::canonicalize(&script_path).unwrap_or(script_path);
    let work_dir = script_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(crate::common::project_temp_dir)
        .join(format!("exp_work_{script_id}"));
    std::fs::create_dir_all(&work_dir)?;
    let bin_path = work_dir.join(format!("exp_{script_id}.exe"));
    // 清理范围：脚本、可执行文件、独立工作目录，以及 Windows rustc 可能生成的 .pdb 调试符号
    let _temp_guard = TempCleanupGuard::new(vec![
        work_dir.clone(),
        script_path.clone(),
        bin_path.clone(),
        script_path.with_extension("pdb"),
        bin_path.with_extension("pdb"),
    ]);

    {
        let mut file = std::fs::File::create(&script_path)?;
        file.write_all(spec.script_content.as_bytes())?;
    }

    // 实际超时时间：clamp 到 [10, MAX_TIMEOUT_SECS]
    let timeout_secs = effective_timeout_secs(spec.timeout_secs);
    let timeout = Duration::from_secs(timeout_secs);

    // 使用 tokio::time::timeout 实现真正的超时控制。
    // 超时后子进程会被 tokio 自动终止（kill_on_drop=true）。
    let output = tokio::time::timeout(timeout, async {
        if ext == "py" {
            let mut cmd = AsyncCommand::new(&interpreter);
            cmd.arg(&script_path).current_dir(&work_dir);
            apply_sandbox_env(&mut cmd);
            cmd.kill_on_drop(true);
            run_command_bounded(cmd, MAX_SANDBOX_OUTPUT_BYTES).await
        } else {
            let mut compile_cmd = AsyncCommand::new("rustc");
            compile_cmd
                .arg(&script_path)
                .arg("-o")
                .arg(&bin_path)
                .current_dir(&work_dir);
            apply_sandbox_env(&mut compile_cmd);
            compile_cmd.kill_on_drop(true);
            let compile = run_command_bounded(compile_cmd, MAX_SANDBOX_OUTPUT_BYTES).await;
            match compile {
                Ok(c) if c.status.success() => {
                    let mut run_cmd = AsyncCommand::new(&bin_path);
                    run_cmd.current_dir(&work_dir);
                    apply_sandbox_env(&mut run_cmd);
                    run_cmd.kill_on_drop(true);
                    run_command_bounded(run_cmd, MAX_SANDBOX_OUTPUT_BYTES).await
                }
                Ok(c) => Ok(c),
                Err(e) => Err(e),
            }
        }
    })
    .await;

    let duration_ms = start.elapsed().as_millis() as u64;

    match output {
        Err(_) => Ok(ExperimentResult {
            script_path: format!("exp_{}.{}", script_id, ext),
            language: spec.language.clone(),
            exit_code: -1,
            stdout: String::new(),
            stderr: format!(
                "实验脚本执行超时（超过 {} 秒）。请缩短脚本或增加超时设置。",
                timeout_secs
            ),
            metrics: serde_json::Value::Null,
            duration_ms,
            success: false,
        }),
        Ok(Err(e)) => Ok(ExperimentResult {
            script_path: format!("exp_{}.{}", script_id, ext),
            language: spec.language.clone(),
            exit_code: -1,
            stdout: String::new(),
            stderr: format!("Failed to execute: {}", e),
            metrics: serde_json::Value::Null,
            duration_ms,
            success: false,
        }),
        Ok(Ok(output)) => {
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            let exit_code = output.status.code().unwrap_or(-1);
            let success = output.status.success();
            let metrics = extract_json_metrics(&stdout);

            Ok(ExperimentResult {
                script_path: format!("exp_{}.{}", script_id, ext),
                language: spec.language.clone(),
                exit_code,
                stdout: {
                    let t = safe_truncate(&stdout, 5000);
                    if t.len() < stdout.len() {
                        format!("{t}...(truncated)")
                    } else {
                        t.to_string()
                    }
                },
                stderr: {
                    let t = safe_truncate(&stderr, 2000);
                    if t.len() < stderr.len() {
                        format!("{t}...(truncated)")
                    } else {
                        t.to_string()
                    }
                },
                metrics,
                duration_ms,
                success,
            })
        }
    }
}

/// 从输出中提取 JSON 行格式的指标
fn extract_json_metrics(stdout: &str) -> serde_json::Value {
    let mut metrics = serde_json::Map::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('{') && trimmed.ends_with('}') {
            if let Ok(obj) = serde_json::from_str::<serde_json::Value>(trimmed) {
                if let Some(map) = obj.as_object() {
                    for (k, v) in map {
                        metrics.insert(k.clone(), v.clone());
                    }
                }
            }
        }
    }
    if metrics.is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::Value::Object(metrics)
    }
}

/// 异步查找 Python 解释器（只在 allow_host_exec 通过后被调用）
async fn find_python() -> String {
    for name in &["python3", "python"] {
        if let Ok(out) = AsyncCommand::new(name).arg("--version").output().await {
            if out.status.success() {
                return name.to_string();
            }
        }
    }
    "python".to_string()
}

#[cfg(test)]
fn python_available() -> bool {
    for name in &["python3", "python"] {
        if std::process::Command::new(name)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_default_policy_blocks_host_execution() {
        let spec = ExperimentSpec {
            title: "blocked_test".to_string(),
            language: "python".to_string(),
            script_content: "print('SHOULD_NOT_RUN')".to_string(),
            hypothesis: "safety gate".to_string(),
            timeout_secs: 10,
        };
        let result = run_experiment_with_policy(&spec, false).await.unwrap();
        assert!(!result.success);
        assert_eq!(result.exit_code, -2);
        assert!(result.stderr.contains("INNOFORGE_ALLOW_HOST_EXEC"));
        assert!(result.stdout.is_empty());
    }

    #[tokio::test]
    async fn test_simple_python_experiment() {
        if !python_available() {
            eprintln!("Skipping test: Python not available");
            return;
        }

        let spec = ExperimentSpec {
            title: "test".to_string(),
            language: "python".to_string(),
            script_content: r#"import json
print(json.dumps({"accuracy": 0.95}))
print("EXPERIMENT_DONE")"#
                .to_string(),
            hypothesis: "test hypothesis".to_string(),
            timeout_secs: 10,
        };
        let result = run_experiment_with_policy(&spec, true).await.unwrap();
        assert!(result.success, "脚本应成功执行: {}", result.stderr);
        assert!(
            result.stdout.contains("EXPERIMENT_DONE"),
            "stdout 应包含完成标记: {}",
            result.stdout
        );
    }

    #[tokio::test]
    #[ignore]
    async fn test_timeout_terminates_script() {
        let spec = ExperimentSpec {
            title: "timeout_test".to_string(),
            language: "python".to_string(),
            script_content: r#"import time
time.sleep(300)"#
                .to_string(),
            hypothesis: "timeout test".to_string(),
            timeout_secs: 5,
        };
        let result = run_experiment_with_policy(&spec, true).await.unwrap();
        assert!(!result.success, "超时脚本应失败");
        assert!(
            result.stderr.contains("超时"),
            "应报告超时错误: {}",
            result.stderr
        );
    }

    #[test]
    fn test_extract_json_metrics() {
        let stdout = r#"Starting...
{"accuracy": 0.95}
{"latency_ms": 12.3}
Done
"#;
        let metrics = extract_json_metrics(stdout);
        assert_eq!(metrics["accuracy"], 0.95);
        assert_eq!(metrics["latency_ms"], 12.3);
    }

    #[test]
    fn test_extract_no_metrics() {
        let stdout = r#"Hello world
No JSON here
"#;
        let metrics = extract_json_metrics(stdout);
        assert!(metrics.is_null());
    }

    /// #73 正向B：safe_truncate 对中文超长输入不 panic，结果前缀是合法 UTF-8。
    #[test]
    fn safe_truncate_chinese_no_panic() {
        let chinese: String = "汉".repeat(40); // 40 个汉字 = 120 字节
                                               // max=10：远小于 120 字节，截断点落在多字节字符中间
        let truncated = crate::ai::client::safe_truncate(&chinese, 10);
        // 不 panic 即通过；再验证结果是合法 UTF-8（&str 保证，但显式断言更清晰）
        assert!(truncated.len() <= 10, "截断后字节数应 ≤ max");
        assert!(truncated.chars().all(|c| c == '汉'), "截断后应只含完整汉字");

        // max=5000：大于输入，应原样返回
        let full = crate::ai::client::safe_truncate(&chinese, 5000);
        assert_eq!(chinese, full, "max 大于输入时应原样返回");
    }

    /// #73 正向B：sandbox 截断逻辑（safe_truncate + 后缀）对中文不 panic。
    #[test]
    fn sandbox_truncation_with_suffix_chinese_no_panic() {
        let chinese: String = "字".repeat(40); // 40 × 3 = 120 字节

        // 模拟 sandbox.rs 中 stdout 的截断逻辑
        let max = 10;
        let t = crate::ai::client::safe_truncate(&chinese, max);
        let result = if t.len() < chinese.len() {
            format!("{t}...(truncated)")
        } else {
            t.to_string()
        };
        // 不 panic + 结果是合法 String（&str → String 保证 UTF-8 合法）
        assert!(result.contains("...(truncated)"), "超长时应追加后缀");
        assert!(result.starts_with('字'), "前缀应保留完整字符");

        // max=5000：不截断，无后缀
        let t2 = crate::ai::client::safe_truncate(&chinese, 5000);
        let result2 = if t2.len() < chinese.len() {
            format!("{t2}...(truncated)")
        } else {
            t2.to_string()
        };
        assert_eq!(chinese, result2, "max 大于输入时应原样返回，无后缀");
    }

    /// #73 正向B：空串与短串不 panic。
    #[test]
    fn safe_truncate_empty_and_short() {
        assert_eq!("", crate::ai::client::safe_truncate("", 10));
        assert_eq!("abc", crate::ai::client::safe_truncate("abc", 10));
        assert_eq!("ab", crate::ai::client::safe_truncate("abc", 2));
    }

    #[test]
    fn sandbox_clamps_timeout_to_10_not_60_and_raii_cleans_temp() {
        assert_eq!(effective_timeout_secs(5), 10);
        assert_eq!(effective_timeout_secs(15), 15);
        assert_eq!(effective_timeout_secs(999), MAX_TIMEOUT_SECS);

        let dir = tempfile::tempdir().expect("tempdir");
        let p1 = dir.path().join("exp_test.py");
        let p2 = dir.path().join("exp_test.exe");
        std::fs::write(&p1, b"print(1)").expect("write p1");
        std::fs::write(&p2, b"bin").expect("write p2");
        {
            let _guard = TempCleanupGuard::new(vec![p1.clone(), p2.clone()]);
            assert!(p1.exists() && p2.exists());
        }
        assert!(!p1.exists() && !p2.exists(), "Drop 必须清理临时文件");
    }

    #[tokio::test]
    async fn sandbox_does_not_leak_secret_env_vars() {
        if !python_available() {
            eprintln!("Skipping test: Python not available");
            return;
        }
        std::env::set_var("INNOFORGE_TEST_SANDBOX_SECRET", "super-secret-value-276");
        let spec = ExperimentSpec {
            title: "env_isolation_test".to_string(),
            language: "python".to_string(),
            script_content: "import os\nprint('LEAK=' + os.environ.get('INNOFORGE_TEST_SANDBOX_SECRET', 'NONE'))\n".to_string(),
            hypothesis: "env clear".to_string(),
            timeout_secs: 10,
        };
        let result = run_experiment_with_policy(&spec, true).await.unwrap();
        assert!(result.success, "stderr={}", result.stderr);
        assert!(
            result.stdout.contains("LEAK=NONE"),
            "子进程不得继承未列入白名单的敏感环境变量: {}",
            result.stdout
        );
    }

    #[tokio::test]
    async fn sandbox_passes_custom_rustup_home_to_child() {
        if !python_available() {
            eprintln!("Skipping test: Python not available");
            return;
        }
        // 模拟自定义工具链位置（如 /opt/rustup 或 D 盘 rustup）：子进程必须拿到透传的 RUSTUP_HOME
        struct RestoreRustupHome(Option<std::ffi::OsString>);
        impl Drop for RestoreRustupHome {
            fn drop(&mut self) {
                match self.0.take() {
                    Some(v) => std::env::set_var("RUSTUP_HOME", v),
                    None => std::env::remove_var("RUSTUP_HOME"),
                }
            }
        }
        let _restore = RestoreRustupHome(std::env::var_os("RUSTUP_HOME"));
        let custom_home = "/opt/innoforge-custom-rustup-home-276";
        std::env::set_var("RUSTUP_HOME", custom_home);
        let spec = ExperimentSpec {
            title: "rustup_home_passthrough".to_string(),
            language: "python".to_string(),
            script_content:
                "import os\nprint('RUSTUP_HOME=' + os.environ.get('RUSTUP_HOME', 'MISSING'))\n"
                    .to_string(),
            hypothesis: "custom RUSTUP_HOME propagates".to_string(),
            timeout_secs: 10,
        };
        let result = run_experiment_with_policy(&spec, true).await.unwrap();
        assert!(result.success, "stderr={}", result.stderr);
        assert!(
            result
                .stdout
                .contains(&format!("RUSTUP_HOME={custom_home}")),
            "自定义 RUSTUP_HOME 必须透传给沙箱子进程: {}",
            result.stdout
        );
    }

    #[test]
    fn sandbox_whitelist_includes_toolchain_paths_but_never_secrets() {
        for key in [
            "RUSTUP_HOME",
            "CARGO_HOME",
            "RUSTUP_TOOLCHAIN",
            "APPDATA",
            "LOCALAPPDATA",
            "ProgramData",
            "SystemDrive",
        ] {
            assert!(
                SANDBOX_ENV_WHITELIST.contains(&key),
                "白名单缺少工具链路径变量 {key}"
            );
        }
        for key in SANDBOX_ENV_WHITELIST {
            let upper = key.to_ascii_uppercase();
            assert!(
                !upper.contains("KEY") && !upper.contains("TOKEN") && !upper.contains("SECRET"),
                "沙箱白名单绝不能透传密钥类变量: {key}"
            );
        }
    }

    #[tokio::test]
    async fn sandbox_drains_output_above_1mib_without_broken_pipe() {
        if !python_available() {
            eprintln!("Skipping test: Python not available");
            return;
        }
        // 输出 > 1 MiB 且尾部打印完成标记：若读满 1MiB 后直接关闭管道，子进程会 BrokenPipe 崩溃，
        // 退出码非 0 且看不到尾部标记。
        let spec = ExperimentSpec {
            title: "bounded_output_drain".to_string(),
            language: "python".to_string(),
            script_content: "import sys\nsys.stdout.write('A' * (2 * 1024 * 1024))\nsys.stdout.write('\\nDRAIN_OK\\n')\nsys.stdout.flush()\n".to_string(),
            hypothesis: "drain rest to sink".to_string(),
            timeout_secs: 15,
        };
        let result = run_experiment_with_policy(&spec, true).await.unwrap();
        assert!(
            result.success,
            "输出超过 1 MiB 应被截断保留且进程正常退出: exit={} stderr={}",
            result.exit_code, result.stderr
        );
        assert_eq!(result.exit_code, 0);
        assert!(
            !result.stdout.contains("DRAIN_OK"),
            "超出 1 MiB 的尾部输出应被截断丢弃"
        );
    }
}
