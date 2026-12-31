use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::Utc;
use serde_json::{json, Value};
use similar::TextDiff;
use uuid::Uuid;

use crate::types::{Artifact, StepItem, StepStatus, ToolRecord};

pub struct ToolExecutionOutput {
    pub record: ToolRecord,
    pub artifact: Option<Artifact>,
    pub steps: Option<Vec<StepItem>>,
}

pub fn resolve_path(workspace: &str, raw: &str) -> PathBuf {
    let p = PathBuf::from(raw);
    if p.is_absolute() {
        p
    } else {
        Path::new(workspace).join(p)
    }
}

pub fn unified_diff(old: &str, new: &str, label: &str) -> String {
    TextDiff::from_lines(old, new)
        .unified_diff()
        .context_radius(3)
        .header(&format!("a/{label}"), &format!("b/{label}"))
        .to_string()
}

pub fn execute_tool(workspace: &str, name: &str, args: &Value) -> ToolExecutionOutput {
    let now = Utc::now();
    let args_str = serde_json::to_string(args).unwrap_or_else(|_| "{}".to_string());

    let (ok, output, artifact, steps) = match name {
        "list_dir" => {
            let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let target = resolve_path(workspace, rel);
            match list_dir_string(&target) {
                Ok(s) => (true, s, None, None),
                Err(e) => (false, format!("Error listing {}: {e}", target.display()), None, None),
            }
        }
        "read_file" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            let target = resolve_path(workspace, path);
            match fs::read_to_string(&target) {
                Ok(content) => {
                    let truncated = if content.len() > 24_000 {
                        format!(
                            "{}\n\n... [truncado: {} bytes totales]",
                            &content[..24_000],
                            content.len()
                        )
                    } else {
                        content
                    };
                    (true, truncated, None, None)
                }
                Err(e) => (false, format!("Error reading {}: {e}", target.display()), None, None),
            }
        }
        "write_file" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
            if path.is_empty() {
                (false, "Missing 'path' argument".to_string(), None, None)
            } else {
                let target = resolve_path(workspace, path);
                let old = fs::read_to_string(&target).unwrap_or_default();
                if let Some(parent) = target.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                match fs::write(&target, content) {
                    Ok(()) => {
                        let diff = unified_diff(&old, content, path);
                        let art = Artifact {
                            id: Uuid::new_v4().to_string(),
                            title: format!("Edit: {path}"),
                            path: Some(target.display().to_string()),
                            content: content.to_string(),
                            diff: Some(diff.clone()),
                            created_at: Utc::now(),
                        };
                        (
                            true,
                            format!(
                                "Wrote {} bytes to {}\n\nDiff:\n{}",
                                content.len(),
                                target.display(),
                                diff
                            ),
                            Some(art),
                            None,
                        )
                    }
                    Err(e) => (false, format!("Error writing {}: {e}", target.display()), None, None),
                }
            }
        }
        "search_text" => {
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let root = resolve_path(workspace, rel);
            if query.is_empty() {
                (false, "Missing 'query' argument".to_string(), None, None)
            } else {
                let mut matches = Vec::new();
                search_recursive(&root, query, &mut matches, 80);
                if matches.is_empty() {
                    (true, format!("No matches found for '{query}'"), None, None)
                } else {
                    (true, matches.join("\n"), None, None)
                }
            }
        }
        "run_command" => {
            let cmd = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
            if cmd.is_empty() {
                (false, "Missing 'command' argument".to_string(), None, None)
            } else {
                let result = run_shell_command(workspace, cmd);
                (result.0, result.1, None, None)
            }
        }
        "update_steps" => {
            let parsed_steps = args
                .get("steps")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|item| {
                            let title = item.get("title")?.as_str()?.to_string();
                            let status = match item
                                .get("status")
                                .and_then(|s| s.as_str())
                                .unwrap_or("pending")
                            {
                                "in_progress" => StepStatus::InProgress,
                                "done" => StepStatus::Done,
                                "failed" => StepStatus::Failed,
                                _ => StepStatus::Pending,
                            };
                            Some(StepItem { title, status })
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            (
                true,
                format!("Updated {} checklist steps", parsed_steps.len()),
                None,
                Some(parsed_steps),
            )
        }
        _ => (false, format!("Unknown tool: {name}"), None, None),
    };

    ToolExecutionOutput {
        record: ToolRecord {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            arguments: args_str,
            output,
            ok,
            timestamp: now,
        },
        artifact,
        steps,
    }
}

pub fn run_shell_command(workspace: &str, cmd: &str) -> (bool, String) {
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

    let out = command.current_dir(workspace).output();

    match out {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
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
            if combined.trim().is_empty() {
                combined = format!("(exit code: {})", output.status.code().unwrap_or(-1));
            }
            if combined.len() > 20_000 {
                combined.truncate(20_000);
                combined.push_str("\n... [output truncated]");
            }
            (output.status.success(), combined)
        }
        Err(e) => (false, format!("Failed to spawn bash: {e}")),
    }
}

fn list_dir_string(dir: &Path) -> std::io::Result<String> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let name = entry.file_name().to_string_lossy().to_string();
        let kind = if file_type.is_dir() { "dir " } else { "file" };
        entries.push(format!("[{kind}] {name}"));
    }
    entries.sort();
    Ok(entries.join("\n"))
}

fn search_recursive(root: &Path, query: &str, out: &mut Vec<String>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let q_lower = query.to_lowercase();
    for entry in entries.flatten() {
        if out.len() >= limit {
            break;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if matches!(name.as_str(), ".git" | "target" | "node_modules" | ".next") {
            continue;
        }
        if path.is_dir() {
            search_recursive(&path, query, out, limit);
        } else if let Ok(content) = fs::read_to_string(&path) {
            for (idx, line) in content.lines().enumerate() {
                if line.to_lowercase().contains(&q_lower) {
                    let snippet = if line.len() > 140 {
                        &line[..140]
                    } else {
                        line
                    };
                    out.push(format!("{}:{}: {}", path.display(), idx + 1, snippet));
                    if out.len() >= limit {
                        break;
                    }
                }
            }
        }
    }
}

pub fn openai_tool_schemas() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "list_dir",
                "description": "List files and directories inside a path relative to workspace.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Relative or absolute path" }
                    },
                    "required": ["path"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "read_file",
                "description": "Read UTF-8 text contents of a file.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "File path to read" }
                    },
                    "required": ["path"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "write_file",
                "description": "Create or overwrite a file and generate a unified diff artifact.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" },
                        "content": { "type": "string" }
                    },
                    "required": ["path", "content"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "search_text",
                "description": "Case-insensitive substring search across files in the workspace.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "path": { "type": "string" }
                    },
                    "required": ["query"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "run_command",
                "description": "Execute a shell command via bash -lc inside the workspace.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "command": { "type": "string" }
                    },
                    "required": ["command"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "update_steps",
                "description": "Update the live checklist shown in the IDE UI.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "steps": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "title": { "type": "string" },
                                    "status": {
                                        "type": "string",
                                        "enum": ["pending", "in_progress", "done", "failed"]
                                    }
                                },
                                "required": ["title", "status"]
                            }
                        }
                    },
                    "required": ["steps"]
                }
            }
        }
    ])
}

pub fn anthropic_tool_schemas() -> Value {
    json!([
        {
            "name": "list_dir",
            "description": "List files and directories inside a path relative to workspace.",
            "input_schema": {
                "type": "object",
                "properties": { "path": { "type": "string" } },
                "required": ["path"]
            }
        },
        {
            "name": "read_file",
            "description": "Read UTF-8 text contents of a file.",
            "input_schema": {
                "type": "object",
                "properties": { "path": { "type": "string" } },
                "required": ["path"]
            }
        },
        {
            "name": "write_file",
            "description": "Create or overwrite a file and generate a unified diff artifact.",
            "input_schema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string" },
                    "content": { "type": "string" }
                },
                "required": ["path", "content"]
            }
        },
        {
            "name": "search_text",
            "description": "Case-insensitive substring search across files in the workspace.",
            "input_schema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "path": { "type": "string" }
                },
                "required": ["query"]
            }
        },
        {
            "name": "run_command",
            "description": "Execute a shell command via bash -lc inside the workspace.",
            "input_schema": {
                "type": "object",
                "properties": { "command": { "type": "string" } },
                "required": ["command"]
            }
        },
        {
            "name": "update_steps",
            "description": "Update the live checklist shown in the IDE UI.",
            "input_schema": {
                "type": "object",
                "properties": {
                    "steps": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "title": { "type": "string" },
                                "status": { "type": "string" }
                            },
                            "required": ["title", "status"]
                        }
                    }
                },
                "required": ["steps"]
            }
        }
    ])
}

pub fn gemini_tool_schemas() -> Value {
    json!([{
        "functionDeclarations": [
            {
                "name": "list_dir",
                "description": "List files and directories inside a path relative to workspace.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": { "path": { "type": "STRING" } },
                    "required": ["path"]
                }
            },
            {
                "name": "read_file",
                "description": "Read UTF-8 text contents of a file.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": { "path": { "type": "STRING" } },
                    "required": ["path"]
                }
            },
            {
                "name": "write_file",
                "description": "Create or overwrite a file and generate a unified diff artifact.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "path": { "type": "STRING" },
                        "content": { "type": "STRING" }
                    },
                    "required": ["path", "content"]
                }
            },
            {
                "name": "search_text",
                "description": "Case-insensitive substring search across files in the workspace.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "query": { "type": "STRING" },
                        "path": { "type": "STRING" }
                    },
                    "required": ["query"]
                }
            },
            {
                "name": "run_command",
                "description": "Execute a shell command via bash -lc inside the workspace.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": { "command": { "type": "STRING" } },
                    "required": ["command"]
                }
            }
        ]
    }])
}
