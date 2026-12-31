use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use chrono::Utc;
use uuid::Uuid;

use crate::security::sandbox::build_shell_command;
use crate::types::{BackgroundTaskRecord, TaskState};

struct RunningHandle {
    child: Child,
    stdin: Option<ChildStdin>,
}

#[derive(Clone, Default)]
pub struct TaskManager {
    records: Arc<Mutex<Vec<BackgroundTaskRecord>>>,
    handles: Arc<Mutex<std::collections::HashMap<String, RunningHandle>>>,
}

impl TaskManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list(&self) -> Vec<BackgroundTaskRecord> {
        self.records.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn status(&self, task_id: &str) -> Option<BackgroundTaskRecord> {
        self.records
            .lock()
            .ok()?
            .iter()
            .find(|r| r.id == task_id)
            .cloned()
    }

    pub fn spawn(&self, workspace: &str, cmd: &str, sandbox: bool) -> Result<String, String> {
        let id = Uuid::new_v4().to_string()[..8].to_string();
        let mut command = build_shell_command(workspace, cmd, sandbox);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = command.spawn().map_err(|e| format!("spawn failed: {e}"))?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let rec = BackgroundTaskRecord {
            id: id.clone(),
            command: cmd.to_string(),
            cwd: workspace.to_string(),
            state: TaskState::Running,
            output: String::new(),
            exit_code: None,
            started_at: Utc::now(),
            finished_at: None,
        };
        if let Ok(mut list) = self.records.lock() {
            list.insert(0, rec);
        }
        if let Ok(mut map) = self.handles.lock() {
            map.insert(id.clone(), RunningHandle { child, stdin });
        }

        // Stream stdout
        if let Some(out) = stdout {
            let records = self.records.clone();
            let tid = id.clone();
            thread::spawn(move || {
                let reader = BufReader::new(out);
                for line in reader.lines().map_while(Result::ok) {
                    append_output(&records, &tid, &line);
                }
            });
        }

        // Stream stderr
        if let Some(err) = stderr {
            let records = self.records.clone();
            let tid = id.clone();
            thread::spawn(move || {
                let reader = BufReader::new(err);
                for line in reader.lines().map_while(Result::ok) {
                    append_output(&records, &tid, &format!("[stderr] {line}"));
                }
            });
        }

        // Poll exit status
        let records = self.records.clone();
        let handles = self.handles.clone();
        let tid = id.clone();
        thread::spawn(move || loop {
            thread::sleep(std::time::Duration::from_millis(120));
            let maybe_exit = {
                let Ok(mut map) = handles.lock() else { break };
                if let Some(h) = map.get_mut(&tid) {
                    h.child.try_wait().ok().flatten()
                } else {
                    break;
                }
            };
            if let Some(status) = maybe_exit {
                if let Ok(mut map) = handles.lock() {
                    map.remove(&tid);
                }
                if let Ok(mut list) = records.lock() {
                    if let Some(r) = list.iter_mut().find(|r| r.id == tid) {
                        if r.state == TaskState::Running {
                            r.state = if status.success() {
                                TaskState::Completed
                            } else {
                                TaskState::Failed
                            };
                        }
                        r.exit_code = status.code();
                        r.finished_at = Some(Utc::now());
                    }
                }
                break;
            }
        });

        Ok(id)
    }

    pub fn send_input(&self, task_id: &str, input: &str) -> Result<(), String> {
        let mut map = self.handles.lock().map_err(|_| "lock poisoned")?;
        let handle = map
            .get_mut(task_id)
            .ok_or_else(|| format!("Tarea '{task_id}' no está corriendo"))?;
        let stdin = handle
            .stdin
            .as_mut()
            .ok_or_else(|| "stdin no disponible".to_string())?;
        writeln!(stdin, "{input}").map_err(|e| format!("write error: {e}"))?;
        stdin.flush().map_err(|e| format!("flush error: {e}"))?;
        Ok(())
    }

    pub fn kill(&self, task_id: &str) -> Result<(), String> {
        let mut removed = self
            .handles
            .lock()
            .map_err(|_| "lock poisoned")?
            .remove(task_id);
        if let Some(ref mut h) = removed {
            let _ = h.child.kill();
            let _ = h.child.wait();
        }
        if let Ok(mut list) = self.records.lock() {
            if let Some(r) = list.iter_mut().find(|r| r.id == task_id) {
                r.state = TaskState::Killed;
                r.finished_at = Some(Utc::now());
            }
        }
        Ok(())
    }
}

fn append_output(records: &Arc<Mutex<Vec<BackgroundTaskRecord>>>, id: &str, line: &str) {
    if let Ok(mut list) = records.lock() {
        if let Some(r) = list.iter_mut().find(|r| r.id == id) {
            if r.output.len() < 32_000 {
                if !r.output.is_empty() {
                    r.output.push('\n');
                }
                r.output.push_str(line);
            }
        }
    }
}
