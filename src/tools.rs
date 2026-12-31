use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use chrono::Utc;
use serde_json::{json, Value};
use similar::{ChangeTag, TextDiff};
use uuid::Uuid;

use crate::agent::artifacts::create_artifact;
use crate::agent::steps::parse_steps_arg;
use crate::agent::subagents::SubagentManager;
use crate::agent::tasks::TaskManager;
use crate::customizations::mcp::{call_mcp_tool, McpConfigFile, McpToolInfo};
use crate::security::permissions::EffectiveSecurity;
use crate::security::sandbox::run_sandboxed_command;
use crate::types::{
    AgentEvent, Artifact, ModifiedFileEntry, ProviderConfig, StepItem, ToolRecord,
};

pub struct ToolContext<'a> {
    pub session_id: &'a str,
    pub workspace: &'a str,
    pub config: &'a ProviderConfig,
    pub security: &'a EffectiveSecurity,
    pub tasks: &'a TaskManager,
    pub subagents: &'a SubagentManager,
    pub mcp_cfg: &'a McpConfigFile,
    pub mcp_tools: &'a [McpToolInfo],
    pub tx: &'a Sender<AgentEvent>,
}

pub struct ToolExecutionOutput {
    pub record: ToolRecord,
    pub artifact: Option<Artifact>,
    pub modified_file: Option<ModifiedFileEntry>,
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

pub fn unified_diff_stats(old: &str, new: &str, label: &str) -> (String, usize, usize) {
    let diff = TextDiff::from_lines(old, new);
    let mut added = 0usize;
    let mut removed = 0usize;
    for change in diff.iter_all_changes() {
        match change.tag() {
            ChangeTag::Insert => added += 1,
            ChangeTag::Delete => removed += 1,
            ChangeTag::Equal => {}
        }
    }
    let unified = diff
        .unified_diff()
        .context_radius(3)
        .header(&format!("a/{label}"), &format!("b/{label}"))
        .to_string();
    (unified, added, removed)
}

pub fn apply_text_replacement(
    original: &str,
    target: &str,
    replacement: &str,
    allow_multiple: bool,
) -> Result<String, String> {
    if target.is_empty() {
        return Err("target_content vacío".to_string());
    }
    let count = original.matches(target).count();
    if count == 0 {
        return Err("No se encontró target_content en el archivo".to_string());
    }
    if count > 1 && !allow_multiple {
        return Err(format!(
            "Se encontraron {count} coincidencias; activa allow_multiple o incluye más contexto"
        ));
    }
    Ok(if allow_multiple {
        original.replace(target, replacement)
    } else {
        original.replacen(target, replacement, 1)
    })
}

pub fn execute_tool(ctx: &ToolContext<'_>, name: &str, args: &Value) -> ToolExecutionOutput {
    let now = Utc::now();
    let args_str = serde_json::to_string(args).unwrap_or_else(|_| "{}".to_string());

    let mut artifact = None;
    let mut modified_file = None;
    let mut steps = None;

    let (ok, output) = match name {
        "list_dir" => {
            let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let target = resolve_path(ctx.workspace, rel);
            match list_dir_string(&target) {
                Ok(s) => (true, s),
                Err(e) => (false, format!("Error listing {}: {e}", target.display())),
            }
        }
        "create_dir" => {
            let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            if rel.trim().is_empty() {
                (false, "Missing 'path' argument".to_string())
            } else {
                let target = resolve_path(ctx.workspace, rel);
                match fs::create_dir_all(&target) {
                    Ok(()) => (true, format!("Carpeta creada: {}", target.display())),
                    Err(e) => (false, format!("Error creando carpeta {}: {e}", target.display())),
                }
            }
        }
        "read_file" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            let target = resolve_path(ctx.workspace, path);
            match fs::read_to_string(&target) {
                Ok(content) => {
                    let truncated = if content.len() > 28_000 {
                        format!(
                            "{}\n\n... [truncado: {} bytes totales]",
                            &content[..28_000],
                            content.len()
                        )
                    } else {
                        content
                    };
                    (true, truncated)
                }
                Err(e) => (false, format!("Error reading {}: {e}", target.display())),
            }
        }
        "write_file" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
            if path.is_empty() {
                (false, "Missing 'path' argument".to_string())
            } else {
                let target = resolve_path(ctx.workspace, path);
                let old = fs::read_to_string(&target).unwrap_or_default();
                if let Some(parent) = target.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                match fs::write(&target, content) {
                    Ok(()) => {
                        let (diff, added, removed) = unified_diff_stats(&old, content, path);
                        let art = create_artifact(
                            ctx.session_id,
                            format!("Edit: {path}"),
                            "diff",
                            Some(target.display().to_string()),
                            content.to_string(),
                            Some(diff.clone()),
                        );
                        artifact = Some(art);
                        modified_file = Some(ModifiedFileEntry {
                            path: path.to_string(),
                            added_lines: added,
                            removed_lines: removed,
                            diff: diff.clone(),
                            timestamp: Utc::now(),
                        });
                        (
                            true,
                            format!(
                                "Wrote {} bytes to {} (+{added}/-{removed})\n\nDiff:\n{diff}",
                                content.len(),
                                target.display()
                            ),
                        )
                    }
                    Err(e) => (false, format!("Error writing {}: {e}", target.display())),
                }
            }
        }
        "replace_file_content" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            let target_content = args.get("target_content").and_then(|v| v.as_str()).unwrap_or("");
            let replacement = args
                .get("replacement_content")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let allow_multi = args
                .get("allow_multiple")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let file_path = resolve_path(ctx.workspace, path);
            match fs::read_to_string(&file_path) {
                Ok(old) => match apply_text_replacement(&old, target_content, replacement, allow_multi) {
                    Ok(new_content) => match fs::write(&file_path, &new_content) {
                        Ok(()) => {
                            let (diff, added, removed) =
                                unified_diff_stats(&old, &new_content, path);
                            artifact = Some(create_artifact(
                                ctx.session_id,
                                format!("Patch: {path}"),
                                "diff",
                                Some(file_path.display().to_string()),
                                new_content,
                                Some(diff.clone()),
                            ));
                            modified_file = Some(ModifiedFileEntry {
                                path: path.to_string(),
                                added_lines: added,
                                removed_lines: removed,
                                diff: diff.clone(),
                                timestamp: Utc::now(),
                            });
                            (
                                true,
                                format!("Patched {path} (+{added}/-{removed})\n\nDiff:\n{diff}"),
                            )
                        }
                        Err(e) => (false, format!("Write failed: {e}")),
                    },
                    Err(e) => (false, e),
                },
                Err(e) => (false, format!("Read failed: {e}")),
            }
        }
        "search_text" => {
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let root = resolve_path(ctx.workspace, rel);
            if query.is_empty() {
                (false, "Missing 'query' argument".to_string())
            } else {
                let mut matches = Vec::new();
                search_recursive(&root, query, &mut matches, 80);
                if matches.is_empty() {
                    (true, format!("No matches found for '{query}'"))
                } else {
                    (true, matches.join("\n"))
                }
            }
        }
        "run_command" => {
            let cmd = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
            let background = args
                .get("background")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if cmd.is_empty() {
                (false, "Missing 'command' argument".to_string())
            } else if background {
                match ctx.tasks.spawn(ctx.workspace, cmd, ctx.security.sandbox_enabled) {
                    Ok(tid) => (
                        true,
                        format!("Tarea en segundo plano iniciada con id '{tid}'. Usa manage_task para ver estado o detenerla."),
                    ),
                    Err(e) => (false, e),
                }
            } else {
                let res = run_sandboxed_command(ctx.workspace, cmd, ctx.security);
                (res.ok, res.output)
            }
        }
        "manage_task" => {
            let action = args.get("action").and_then(|v| v.as_str()).unwrap_or("list");
            let task_id = args.get("task_id").and_then(|v| v.as_str()).unwrap_or("");
            let input = args.get("input").and_then(|v| v.as_str()).unwrap_or("");
            match action {
                "list" => {
                    let list = ctx.tasks.list();
                    let summary = if list.is_empty() {
                        "No hay tareas en segundo plano.".to_string()
                    } else {
                        list.iter()
                            .map(|t| format!("[{}] {} — {}", t.state.label(), t.id, t.command))
                            .collect::<Vec<_>>()
                            .join("\n")
                    };
                    (true, summary)
                }
                "status" => match ctx.tasks.status(task_id) {
                    Some(t) => (
                        true,
                        format!("Task {} [{}]\n$ {}\n{}", t.id, t.state.label(), t.command, t.output),
                    ),
                    None => (false, format!("Tarea '{task_id}' no encontrada")),
                },
                "kill" => match ctx.tasks.kill(task_id) {
                    Ok(()) => (true, format!("Tarea '{task_id}' detenida")),
                    Err(e) => (false, e),
                },
                "send_input" => match ctx.tasks.send_input(task_id, input) {
                    Ok(()) => (true, format!("Entrada enviada a '{task_id}'")),
                    Err(e) => (false, e),
                },
                _ => (false, format!("Acción manage_task desconocida: {action}")),
            }
        }
        "update_steps" => {
            let parsed = parse_steps_arg(args);
            let count = parsed.len();
            steps = Some(parsed);
            (true, format!("Updated {count} checklist steps"))
        }
        "save_artifact" => {
            let title = args.get("title").and_then(|v| v.as_str()).unwrap_or("Artefacto");
            let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
            let kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("report");
            let art = create_artifact(ctx.session_id, title, kind, None, content, None);
            artifact = Some(art);
            (true, format!("Artefacto '{title}' guardado"))
        }
        "invoke_subagent" => {
            let role = args.get("role").and_then(|v| v.as_str()).unwrap_or("Subagent");
            let prompt = args.get("prompt").and_then(|v| v.as_str()).unwrap_or("");
            if prompt.is_empty() {
                (false, "Missing 'prompt' argument".to_string())
            } else {
                let id = ctx.subagents.invoke(
                    role.to_string(),
                    prompt.to_string(),
                    ctx.config.clone(),
                    ctx.workspace.to_string(),
                    ctx.tx.clone(),
                );
                (
                    true,
                    format!("Subagente '{role}' lanzado en segundo plano (id: {id}). Revisa el panel auxiliar > Subagentes."),
                )
            }
        }
        "send_message" => {
            let id = args.get("subagent_id").and_then(|v| v.as_str()).unwrap_or("");
            let message = args.get("message").and_then(|v| v.as_str()).unwrap_or("");
            match ctx.subagents.send_message(
                id,
                message.to_string(),
                ctx.config.clone(),
                ctx.workspace.to_string(),
                ctx.tx.clone(),
            ) {
                Ok(()) => (true, format!("Mensaje enviado al subagente '{id}'")),
                Err(e) => (false, e),
            }
        }
        "manage_subagents" => {
            let action = args.get("action").and_then(|v| v.as_str()).unwrap_or("list");
            let id = args.get("subagent_id").and_then(|v| v.as_str()).unwrap_or("");
            match action {
                "list" => {
                    let list = ctx.subagents.list();
                    if list.is_empty() {
                        (true, "No hay subagentes activos.".to_string())
                    } else {
                        let s = list
                            .iter()
                            .map(|r| format!("[{}] {} ({})", r.state.label(), r.role, r.id))
                            .collect::<Vec<_>>()
                            .join("\n");
                        (true, s)
                    }
                }
                "kill" => {
                    ctx.subagents.kill(id, Some(ctx.tx));
                    (true, format!("Subagente '{id}' detenido"))
                }
                "kill_all" => {
                    ctx.subagents.kill_all(Some(ctx.tx));
                    (true, "Todos los subagentes detenidos".to_string())
                }
                _ => (false, format!("Acción manage_subagents desconocida: {action}")),
            }
        }
        other if other.starts_with("mcp__") => {
            if let Some(tool) = ctx
                .mcp_tools
                .iter()
                .find(|t| format!("mcp__{}__{}", sanitize_ident(&t.server), sanitize_ident(&t.name)) == other)
            {
                if let Some(cfg) = ctx.mcp_cfg.mcp_servers.get(&tool.server) {
                    match call_mcp_tool(&tool.server, cfg, &tool.name, args) {
                        Ok(out) => (true, out),
                        Err(e) => (false, e),
                    }
                } else {
                    (false, format!("Configuración MCP '{}' no encontrada", tool.server))
                }
            } else {
                (false, format!("Herramienta MCP no encontrada: {other}"))
            }
        }
        _ => (false, format!("Unknown tool: {name}")),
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
        modified_file,
        steps,
    }
}

pub fn sanitize_ident(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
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

fn base_tool_defs() -> Vec<(String, String, Value)> {
    vec![
        (
            "list_dir".into(),
            "List files and directories inside a path.".into(),
            json!({
                "type": "object",
                "properties": { "path": { "type": "string" } },
                "required": ["path"]
            }),
        ),
        (
            "create_dir".into(),
            "Create a directory (and missing parent directories) instantly inside the workspace.".into(),
            json!({
                "type": "object",
                "properties": { "path": { "type": "string" } },
                "required": ["path"]
            }),
        ),
        (
            "read_file".into(),
            "Read UTF-8 text contents of a file.".into(),
            json!({
                "type": "object",
                "properties": { "path": { "type": "string" } },
                "required": ["path"]
            }),
        ),
        (
            "write_file".into(),
            "Create or overwrite a file and generate a unified diff artifact.".into(),
            json!({
                "type": "object",
                "properties": { "path": { "type": "string" }, "content": { "type": "string" } },
                "required": ["path", "content"]
            }),
        ),
        (
            "replace_file_content".into(),
            "Apply a targeted search-and-replace patch inside an existing file.".into(),
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string" },
                    "target_content": { "type": "string" },
                    "replacement_content": { "type": "string" },
                    "allow_multiple": { "type": "boolean" }
                },
                "required": ["path", "target_content", "replacement_content"]
            }),
        ),
        (
            "search_text".into(),
            "Case-insensitive substring search across files in the workspace.".into(),
            json!({
                "type": "object",
                "properties": { "query": { "type": "string" }, "path": { "type": "string" } },
                "required": ["query"]
            }),
        ),
        (
            "run_command".into(),
            "Execute a shell command inside the workspace sandbox (optional background=true).".into(),
            json!({
                "type": "object",
                "properties": { "command": { "type": "string" }, "background": { "type": "boolean" } },
                "required": ["command"]
            }),
        ),
        (
            "manage_task".into(),
            "Manage background tasks: list, status, send_input, or kill.".into(),
            json!({
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["list", "status", "kill", "send_input"] },
                    "task_id": { "type": "string" },
                    "input": { "type": "string" }
                },
                "required": ["action"]
            }),
        ),
        (
            "update_steps".into(),
            "Update the live checklist shown in the Orbit UI.".into(),
            json!({
                "type": "object",
                "properties": {
                    "steps": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "title": { "type": "string" },
                                "status": { "type": "string", "enum": ["pending", "in_progress", "done", "failed", "skipped"] }
                            },
                            "required": ["title", "status"]
                        }
                    }
                },
                "required": ["steps"]
            }),
        ),
        (
            "save_artifact".into(),
            "Save a persistent Markdown report or plan artifact for this conversation.".into(),
            json!({
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "content": { "type": "string" },
                    "kind": { "type": "string" }
                },
                "required": ["title", "content"]
            }),
        ),
        (
            "ask_question".into(),
            "Ask the user an interactive multiple-choice question when requirements are ambiguous.".into(),
            json!({
                "type": "object",
                "properties": {
                    "question": { "type": "string" },
                    "options": { "type": "array", "items": { "type": "string" } },
                    "allow_multi": { "type": "boolean" }
                },
                "required": ["question", "options"]
            }),
        ),
        (
            "invoke_subagent".into(),
            "Spawn a concurrent background subagent with a specialized role and prompt.".into(),
            json!({
                "type": "object",
                "properties": {
                    "role": { "type": "string" },
                    "prompt": { "type": "string" }
                },
                "required": ["role", "prompt"]
            }),
        ),
        (
            "send_message".into(),
            "Send a follow-up message to an existing subagent.".into(),
            json!({
                "type": "object",
                "properties": {
                    "subagent_id": { "type": "string" },
                    "message": { "type": "string" }
                },
                "required": ["subagent_id", "message"]
            }),
        ),
        (
            "manage_subagents".into(),
            "List or kill concurrent subagents.".into(),
            json!({
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["list", "kill", "kill_all"] },
                    "subagent_id": { "type": "string" }
                },
                "required": ["action"]
            }),
        ),
    ]
}

fn all_tool_defs(mcp_tools: &[McpToolInfo]) -> Vec<(String, String, Value)> {
    let mut defs = base_tool_defs();
    for t in mcp_tools {
        let name = format!("mcp__{}__{}", sanitize_ident(&t.server), sanitize_ident(&t.name));
        defs.push((
            name,
            format!("[MCP:{}] {}", t.server, t.description),
            t.input_schema.clone(),
        ));
    }
    defs
}

pub fn openai_tool_schemas(mcp_tools: &[McpToolInfo]) -> Value {
    let items: Vec<Value> = all_tool_defs(mcp_tools)
        .into_iter()
        .map(|(name, desc, params)| {
            json!({
                "type": "function",
                "function": { "name": name, "description": desc, "parameters": params }
            })
        })
        .collect();
    Value::Array(items)
}

pub fn anthropic_tool_schemas(mcp_tools: &[McpToolInfo]) -> Value {
    let items: Vec<Value> = all_tool_defs(mcp_tools)
        .into_iter()
        .map(|(name, desc, params)| {
            json!({ "name": name, "description": desc, "input_schema": params })
        })
        .collect();
    Value::Array(items)
}

pub fn gemini_tool_schemas(mcp_tools: &[McpToolInfo]) -> Value {
    let decls: Vec<Value> = all_tool_defs(mcp_tools)
        .into_iter()
        .map(|(name, desc, params)| {
            json!({ "name": name, "description": desc, "parameters": params })
        })
        .collect();
    json!([{ "functionDeclarations": decls }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_targeted_diff_replacement_safely() {
        let orig = "fn main() {\n    let x = 1;\n}\n";
        let updated = apply_text_replacement(orig, "let x = 1;", "let x = 42;", false).unwrap();
        assert!(updated.contains("let x = 42;"));
        let (diff, added, removed) = unified_diff_stats(orig, &updated, "src/main.rs");
        assert!(diff.contains("-    let x = 1;"));
        assert!(diff.contains("+    let x = 42;"));
        assert_eq!(added, 1);
        assert_eq!(removed, 1);

        assert!(apply_text_replacement("a a", "a", "b", false).is_err());
        assert_eq!(apply_text_replacement("a a", "a", "b", true).unwrap(), "b b");
    }
}
