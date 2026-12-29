use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const MAX_OUTPUT_BYTES: usize = 64 * 1024;
const RUST_COMPILE_TIMEOUT_MS: u64 = 15_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeStatus {
    pub python: Option<String>,
    pub node: Option<String>,
    pub rustc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunOutcome {
    pub passed: bool,
    pub timed_out: bool,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u64,
    pub runtime_used: String,
}

struct TempRunDir(PathBuf);

impl TempRunDir {
    fn new() -> Result<Self, String> {
        let nanos = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("hcl_run_{}_{}", std::process::id(), nanos));
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create temp sandbox directory: {e}"))?;
        Ok(Self(dir))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempRunDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn is_real_executable(path: &Path) -> bool {
    let s = path.to_string_lossy().to_lowercase();
    if s.contains("\\windowsapps\\") {
        return false;
    }
    path.is_file()
}

fn find_on_path(binary_name: &str) -> Option<String> {
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        let candidate = dir.join(binary_name);
        if is_real_executable(&candidate) {
            return Some(candidate.to_string_lossy().to_string());
        }
    }
    None
}

fn find_python() -> Option<String> {
    if let Some(local_app) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(local_app).join("Programs").join("Python");
        for sub in ["Python313", "Python312", "Python311", "Python310"] {
            let candidate = base.join(sub).join("python.exe");
            if is_real_executable(&candidate) {
                return Some(candidate.to_string_lossy().to_string());
            }
        }
    }
    #[cfg(windows)]
    {
        find_on_path("python.exe")
    }
    #[cfg(not(windows))]
    {
        find_on_path("python3").or_else(|| find_on_path("python"))
    }
}

fn find_node() -> Option<String> {
    #[cfg(windows)]
    {
        find_on_path("node.exe").or_else(|| {
            let fallback = PathBuf::from(r"C:\nvm4w\nodejs\node.exe");
            if is_real_executable(&fallback) {
                Some(fallback.to_string_lossy().to_string())
            } else {
                None
            }
        })
    }
    #[cfg(not(windows))]
    {
        find_on_path("node")
    }
}

fn find_rustc() -> Option<String> {
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        #[cfg(windows)]
        let candidate = PathBuf::from(home).join(".cargo").join("bin").join("rustc.exe");
        #[cfg(not(windows))]
        let candidate = PathBuf::from(home).join(".cargo").join("bin").join("rustc");
        if is_real_executable(&candidate) {
            return Some(candidate.to_string_lossy().to_string());
        }
    }
    #[cfg(windows)]
    {
        find_on_path("rustc.exe")
    }
    #[cfg(not(windows))]
    {
        find_on_path("rustc")
    }
}

pub fn detect_runtimes() -> RuntimeStatus {
    RuntimeStatus {
        python: find_python(),
        node: find_node(),
        rustc: find_rustc(),
    }
}

fn read_stream_capped<R: Read>(mut reader: R) -> String {
    let mut kept = Vec::new();
    let mut truncated = false;
    let mut chunk = [0u8; 4096];

    loop {
        match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                if kept.len() < MAX_OUTPUT_BYTES {
                    let take = (MAX_OUTPUT_BYTES - kept.len()).min(n);
                    kept.extend_from_slice(&chunk[..take]);
                    if take < n {
                        truncated = true;
                    }
                } else {
                    truncated = true;
                }
            }
            Err(_) => break,
        }
    }

    let mut text = String::from_utf8_lossy(&kept).to_string();
    if truncated {
        text.push_str("\n[output truncated at 64 KB]");
    }
    text
}

type ExecResult = (bool, bool, Option<i32>, String, String, u64);

fn run_command_with_timeout(
    program: &str,
    args: &[&str],
    cwd: &Path,
    timeout_ms: u64,
) -> Result<ExecResult, String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let start = Instant::now();
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to start runtime '{program}': {e}"))?;

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let out_handle = thread::spawn(move || stdout_pipe.map(read_stream_capped).unwrap_or_default());
    let err_handle = thread::spawn(move || stderr_pipe.map(read_stream_capped).unwrap_or_default());

    let limit = Duration::from_millis(timeout_ms);
    let mut timed_out = false;
    let exit_status;

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                exit_status = Some(status);
                break;
            }
            Ok(None) => {
                if start.elapsed() >= limit {
                    timed_out = true;
                    let _ = child.kill();
                    exit_status = child.wait().ok();
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(e) => {
                let _ = child.kill();
                return Err(format!("Failed while waiting for process: {e}"));
            }
        }
    }

    let duration_ms = start.elapsed().as_millis() as u64;
    let stdout = out_handle.join().unwrap_or_default();
    let stderr = err_handle.join().unwrap_or_default();
    let exit_code = exit_status.and_then(|s| s.code());
    let passed = !timed_out && exit_code == Some(0);

    Ok((passed, timed_out, exit_code, stdout, stderr, duration_ms))
}

pub fn run_code(
    language: &str,
    user_code: &str,
    test_harness: &str,
    timeout_ms: u64,
) -> Result<RunOutcome, String> {
    let clamped_timeout = timeout_ms.clamp(200, 10_000);
    let temp = TempRunDir::new()?;
    let combined = format!("{user_code}\n\n{test_harness}\n");

    match language {
        "python" => {
            let bin = find_python()
                .ok_or_else(|| "Python runtime not found on this machine.".to_string())?;
            let script = temp.path().join("solution.py");
            fs::write(&script, combined)
                .map_err(|e| format!("Failed to write solution.py: {e}"))?;
            let (passed, timed_out, exit_code, stdout, stderr, duration_ms) =
                run_command_with_timeout(&bin, &["-I", "-u", "solution.py"], temp.path(), clamped_timeout)?;
            Ok(RunOutcome {
                passed,
                timed_out,
                exit_code,
                stdout,
                stderr,
                duration_ms,
                runtime_used: bin,
            })
        }
        "javascript" => {
            let bin = find_node()
                .ok_or_else(|| "Node.js runtime not found on this machine.".to_string())?;
            let script = temp.path().join("solution.mjs");
            fs::write(&script, combined)
                .map_err(|e| format!("Failed to write solution.mjs: {e}"))?;
            let (passed, timed_out, exit_code, stdout, stderr, duration_ms) =
                run_command_with_timeout(&bin, &["solution.mjs"], temp.path(), clamped_timeout)?;
            Ok(RunOutcome {
                passed,
                timed_out,
                exit_code,
                stdout,
                stderr,
                duration_ms,
                runtime_used: bin,
            })
        }
        "rust" => {
            let rustc = find_rustc()
                .ok_or_else(|| "Rust compiler (rustc) not found on this machine.".to_string())?;
            let src = temp.path().join("solution.rs");
            let out_bin_name = if cfg!(windows) { "solution.exe" } else { "solution" };
            let out_bin_path = temp.path().join(out_bin_name);
            fs::write(&src, combined)
                .map_err(|e| format!("Failed to write solution.rs: {e}"))?;

            let (compiled, compile_timeout, compile_code, compile_out, compile_err, compile_ms) =
                run_command_with_timeout(
                    &rustc,
                    &["--edition", "2021", "solution.rs", "-o", out_bin_name],
                    temp.path(),
                    RUST_COMPILE_TIMEOUT_MS,
                )?;
            if !compiled {
                return Ok(RunOutcome {
                    passed: false,
                    timed_out: compile_timeout,
                    exit_code: compile_code,
                    stdout: compile_out,
                    stderr: if compile_err.is_empty() {
                        "Compilation failed.".to_string()
                    } else {
                        compile_err
                    },
                    duration_ms: compile_ms,
                    runtime_used: rustc,
                });
            }

            let exe_str = out_bin_path.to_string_lossy().to_string();
            let (passed, timed_out, exit_code, stdout, stderr, run_ms) =
                run_command_with_timeout(&exe_str, &[], temp.path(), clamped_timeout)?;
            Ok(RunOutcome {
                passed,
                timed_out,
                exit_code,
                stdout,
                stderr,
                duration_ms: compile_ms + run_ms,
                runtime_used: rustc,
            })
        }
        other => Err(format!("Unsupported coding language '{other}'.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_infinite_loop_is_killed_on_timeout() {
        let res = run_code("python", "while True:\n    pass", "", 600).unwrap();
        assert!(res.timed_out);
        assert!(!res.passed);
        assert!(res.duration_ms < 4500);
    }

    #[test]
    fn python_pass_and_fail_tests() {
        let pass = run_code("python", "def add(a, b): return a + b", "assert add(2, 3) == 5\nprint('OK')", 5000).unwrap();
        assert!(pass.passed);
        assert!(!pass.timed_out);
        assert!(pass.stdout.contains("OK"));

        let fail = run_code("python", "def add(a, b): return a - b", "assert add(2, 3) == 5", 5000).unwrap();
        assert!(!fail.passed);
        assert!(!fail.timed_out);
        assert!(!fail.stderr.is_empty());
    }

    #[test]
    fn stdout_is_capped_without_deadlock() {
        let res = run_code("python", "print('A' * 150000)", "", 5000).unwrap();
        assert!(res.passed);
        assert!(res.stdout.len() <= 66_000);
        assert!(res.stdout.contains("[output truncated"));
    }

    #[test]
    fn node_pass_test() {
        let res = run_code(
            "javascript",
            "import assert from 'node:assert/strict';\nconst mul = (a, b) => a * b;",
            "assert.equal(mul(3, 4), 12);\nconsole.log('NODE_OK');",
            5000,
        )
        .unwrap();
        assert!(res.passed);
        assert!(res.stdout.contains("NODE_OK"));
    }

    #[test]
    fn rust_pass_test() {
        let res = run_code(
            "rust",
            "fn square(x: i32) -> i32 { x * x }",
            "fn main() { assert_eq!(square(6), 36); println!(\"RUST_OK\"); }",
            5000,
        )
        .unwrap();
        assert!(res.passed, "rust stderr: {}", res.stderr);
        assert!(res.stdout.contains("RUST_OK"));
    }
}
