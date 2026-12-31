use std::fs;
use std::path::Path;

use crate::customizations::mcp::McpServerStatus;
use crate::types::{RuleInfo, Session};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MentionKind {
    File,
    Folder,
    Conversation,
    Terminal,
    Rule,
    Mcp,
}

impl MentionKind {
    pub fn badge(&self) -> &'static str {
        match self {
            MentionKind::File => "archivo",
            MentionKind::Folder => "carpeta",
            MentionKind::Conversation => "chat",
            MentionKind::Terminal => "terminal",
            MentionKind::Rule => "rule",
            MentionKind::Mcp => "mcp",
        }
    }
}

#[derive(Debug, Clone)]
pub struct MentionItem {
    pub kind: MentionKind,
    pub label: String,
    pub insert_text: String,
    pub detail: String,
}

/// Extract the active `@query` token at the end of the composer input, if any.
pub fn extract_active_mention(input: &str) -> Option<&str> {
    let idx = input.rfind('@')?;
    if idx > 0 {
        let prev = input[..idx].chars().last()?;
        if !prev.is_whitespace() && prev != '(' && prev != '[' {
            return None;
        }
    }
    let query = &input[idx + 1..];
    if query.contains(' ') || query.contains('\n') {
        return None;
    }
    Some(query)
}

/// Replace the trailing `@query` token with the chosen mention insert string.
pub fn apply_mention(input: &str, insert_text: &str) -> String {
    if let Some(idx) = input.rfind('@') {
        format!("{}{} ", &input[..idx], insert_text)
    } else {
        format!("{input}{insert_text} ")
    }
}

pub fn build_mention_suggestions(
    query: &str,
    workspace: &str,
    sessions: &[Session],
    rules: &[RuleInfo],
    mcp_servers: &[McpServerStatus],
    has_terminal_output: bool,
) -> Vec<MentionItem> {
    let q = query.to_lowercase();
    let mut items = Vec::new();

    // Terminal mention
    if has_terminal_output {
        items.push(MentionItem {
            kind: MentionKind::Terminal,
            label: "terminal".to_string(),
            insert_text: "@terminal".to_string(),
            detail: "Última salida de la terminal integrada".to_string(),
        });
    }

    // Rules
    for r in rules {
        items.push(MentionItem {
            kind: MentionKind::Rule,
            label: r.name.clone(),
            insert_text: format!("@rule:{}", r.name),
            detail: format!("Regla ({})", r.scope),
        });
    }

    // MCP servers & tools
    for srv in mcp_servers {
        items.push(MentionItem {
            kind: MentionKind::Mcp,
            label: srv.name.clone(),
            insert_text: format!("@mcp:{}", srv.name),
            detail: format!("Servidor MCP ({} tools)", srv.tools.len()),
        });
        for tool in &srv.tools {
            items.push(MentionItem {
                kind: MentionKind::Mcp,
                label: format!("{}:{}", srv.name, tool.name),
                insert_text: format!("@mcp:{}:{}", srv.name, tool.name),
                detail: tool.description.clone(),
            });
        }
    }

    // Conversations
    for s in sessions.iter().take(12) {
        items.push(MentionItem {
            kind: MentionKind::Conversation,
            label: s.title.clone(),
            insert_text: format!("@chat:{}", s.title.replace(' ', "_")),
            detail: format!("{} mensajes", s.messages.len()),
        });
    }

    // Workspace files & folders (capped scan for fast UI)
    let ws = Path::new(workspace);
    let mut file_items = Vec::new();
    collect_workspace_entries(ws, ws, 0, 3, 60, &mut file_items);
    items.extend(file_items);

    items
        .into_iter()
        .filter(|it| {
            q.is_empty()
                || it.label.to_lowercase().contains(&q)
                || it.insert_text.to_lowercase().contains(&q)
                || it.kind.badge().contains(&q)
        })
        .take(18)
        .collect()
}

fn collect_workspace_entries(
    base: &Path,
    dir: &Path,
    depth: usize,
    max_depth: usize,
    limit: usize,
    out: &mut Vec<MentionItem>,
) {
    if depth > max_depth || out.len() >= limit {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= limit {
            break;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if matches!(name.as_str(), ".git" | "target" | "node_modules" | ".next" | "dist") {
            continue;
        }
        let rel = path
            .strip_prefix(base)
            .unwrap_or(&path)
            .display()
            .to_string()
            .replace('\\', "/");

        if path.is_dir() {
            out.push(MentionItem {
                kind: MentionKind::Folder,
                label: rel.clone(),
                insert_text: format!("@{rel}/"),
                detail: "Carpeta".to_string(),
            });
            collect_workspace_entries(base, &path, depth + 1, max_depth, limit, out);
        } else {
            out.push(MentionItem {
                kind: MentionKind::File,
                label: rel.clone(),
                insert_text: format!("@{rel}"),
                detail: "Archivo".to_string(),
            });
        }
    }
}

/// Resolve inline `@terminal` and `@file` mentions into context text injected for the agent.
pub fn resolve_mentions_context(
    input: &str,
    workspace: &str,
    terminal_summary: Option<&str>,
) -> String {
    let mut ctx = String::new();
    for token in input.split_whitespace() {
        if let Some(m) = token.strip_prefix('@') {
            if m == "terminal" {
                if let Some(t) = terminal_summary {
                    ctx.push_str(&format!("\n\n[Context @terminal]\n{t}\n"));
                }
            } else if !m.starts_with("chat:")
                && !m.starts_with("rule:")
                && !m.starts_with("mcp:")
                && !m.ends_with('/')
            {
                let path = Path::new(workspace).join(m);
                if path.is_file() {
                    if let Ok(content) = fs::read_to_string(&path) {
                        let clipped = if content.len() > 8_000 {
                            format!("{}...\n[truncado]", &content[..8_000])
                        } else {
                            content
                        };
                        ctx.push_str(&format!("\n\n[Context @{m}]\n```\n{clipped}\n```\n"));
                    }
                }
            }
        }
    }
    ctx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_and_applies_at_mentions() {
        assert_eq!(extract_active_mention("revisa @src/ma"), Some("src/ma"));
        assert_eq!(extract_active_mention("user@example.com"), None);
        assert_eq!(extract_active_mention("@"), Some(""));
        assert_eq!(extract_active_mention("revisa @foo bar"), None);
        assert_eq!(
            apply_mention("revisa @src/ma", "@src/main.rs"),
            "revisa @src/main.rs "
        );
    }
}
