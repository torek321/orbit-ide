use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::security::permissions::EffectiveSecurity;

#[derive(Debug, Clone)]
pub struct SandboxResult {
    pub ok: bool,
    pub exit_code: Option<i32>,
    pub output: String,
    pub timed_out: bool,
}

/// Build a cross-platform command restricted to `cwd`, suppressing Windows console windows.
pub fn build_shell_command(workspace: &str, cmd: &str, sandbox: bool) -> Command {
    #[cfg(target_os = "windows")]
    let mut command = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut c = Command::new("powershell.exe");
        c.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", cmd])
            .creation_flags(CREATE_NO_WINDOW);
        c
    };

    #[cfg(not(target_os = "windows"))]
    let mut command = {
        let mut c = Command::new("bash");
        c.args(["-lc", cmd]);
        c
    };

    let ws_path = Path::new(workspace);
    if ws_path.is_dir() {
        command.current_dir(ws_path);
    }

    if sandbox {
        command.env("ORBIT_SANDBOX", "1");
        command.env("GIT_TERMINAL_PROMPT", "0");
        // Strip obvious secrets so sandboxed commands cannot exfiltrate API keys
        for (key, _) in std::env::vars() {
            let up = key.to_uppercase();
            if up.contains("API_KEY")
                || up.contains("SECRET")
                || up.contains("PASSWORD")
                || up.ends_with("_TOKEN")
            {
                command.env_remove(&key);
            }
        }
    }

    command
}

/// Execute a command under the effective security policy with timeout enforcement.
pub fn run_sandboxed_command(
    workspace: &str,
    cmd: &str,
    security: &EffectiveSecurity,
) -> SandboxResult {
    if let Some(reason) = security.is_command_denied(cmd) {
        return SandboxResult {
            ok: false,
            exit_code: None,
            output: reason,
            timed_out: false,
        };
    }

    let mut command = build_shell_command(workspace, cmd, security.sandbox_enabled);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => {
            return SandboxResult {
                ok: false,
                exit_code: None,
                output: format!("No se pudo iniciar el proceso: {e}"),
                timed_out: false,
            };
        }
    };

    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();

    let (out_tx, out_rx) = mpsc::channel();
    thread::spawn(move || {
        let mut s = String::new();
        if let Some(ref mut p) = stdout_pipe {
            let _ = p.read_to_string(&mut s);
        }
        let _ = out_tx.send(s);
    });

    let (err_tx, err_rx) = mpsc::channel();
    thread::spawn(move || {
        let mut s = String::new();
        if let Some(ref mut p) = stderr_pipe {
            let _ = p.read_to_string(&mut s);
        }
        let _ = err_tx.send(s);
    });

    let timeout = Duration::from_secs(security.command_timeout_secs.max(5));
    let start = std::time::Instant::now();
    let mut status = None;
    let mut timed_out = false;

    loop {
        match child.try_wait() {
            Ok(Some(st)) => {
                status = Some(st);
                break;
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                thread::sleep(Duration::from_millis(40));
            }
            Err(_) => break,
        }
    }

    let stdout = out_rx.recv_timeout(Duration::from_secs(2)).unwrap_or_default();
    let stderr = err_rx.recv_timeout(Duration::from_secs(2)).unwrap_or_default();

    let mut combined = String::new();
    if !stdout.is_empty() {
        combined.push_str(&stdout);
    }
    if !stderr.is_empty() {
        if !combined.is_empty() {
            combined.push('\n');
        }
        combined.push_str("[stderr]\n");
        combined.push_str(&stderr);
    }
    if timed_out {
        combined.push_str(&format!(
            "\n[timeout] Proceso detenido después de {}s",
            timeout.as_secs()
        ));
    }
    if combined.trim().is_empty() {
        let code = status.and_then(|s| s.code()).unwrap_or(-1);
        combined = format!("(exit code: {code})");
    }
    if combined.len() > 24_000 {
        combined.truncate(24_000);
        combined.push_str("\n... [output truncated]");
    }

    SandboxResult {
        ok: !timed_out && status.map(|s| s.success()).unwrap_or(false),
        exit_code: status.and_then(|s| s.code()),
        output: combined,
        timed_out,
    }
}
