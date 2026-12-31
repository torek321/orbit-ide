use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::types::{CustomAgentDef, PluginInfo};

pub fn load_plugins(workspace: &str, enabled_overrides: &HashMap<String, bool>) -> Vec<PluginInfo> {
    let mut out = Vec::new();
    let mut roots = vec![
        Path::new(workspace).join(".agents/plugins"),
        Path::new(workspace).join("_agents/plugins"),
    ];
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        roots.push(Path::new(&home).join(".gemini/config/plugins"));
    }

    for root in roots {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let manifest = p.join("plugin.json");
            if !manifest.is_file() {
                continue;
            }
            let dir_name = entry.file_name().to_string_lossy().to_string();
            let raw = fs::read_to_string(&manifest).unwrap_or_else(|_| "{}".to_string());
            let val: Value = serde_json::from_str(&raw).unwrap_or_default();
            let name = val
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(&dir_name)
                .to_string();
            let description = val
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("Plugin local")
                .to_string();
            let author = val.get("author").and_then(|v| {
                v.as_str()
                    .map(|s| s.to_string())
                    .or_else(|| v.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
            });
            let default_enabled = !val.get("disabled").and_then(|v| v.as_bool()).unwrap_or(false);
            let enabled = *enabled_overrides.get(&dir_name).unwrap_or(&default_enabled);

            let skills_count = count_sub_entries(&p.join("skills"));
            let rules_count = count_sub_entries(&p.join("rules"));
            let hooks_count = if p.join("hooks.json").is_file() { 1 } else { 0 };
            let mcp_count = if p.join("mcp_config.json").is_file() { 1 } else { 0 };

            out.push(PluginInfo {
                dir_name,
                name,
                description,
                path: p.display().to_string(),
                author,
                enabled,
                skills_count,
                rules_count,
                hooks_count,
                mcp_count,
            });
        }
    }

    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn count_sub_entries(dir: &Path) -> usize {
    fs::read_dir(dir).map(|it| it.count()).unwrap_or(0)
}

pub fn load_custom_agents(workspace: &str) -> Vec<CustomAgentDef> {
    let mut out = vec![
        CustomAgentDef {
            id: "researcher".to_string(),
            name: "Codebase Researcher".to_string(),
            description: "Explora archivos y arquitectura en modo lectura.".to_string(),
            system_prompt: "You are a concise research subagent. Inspect files and report exact paths and findings.".to_string(),
            model: Some("gemini-helium".to_string()),
            path: "builtin://researcher".to_string(),
        },
        CustomAgentDef {
            id: "reviewer".to_string(),
            name: "Code Reviewer".to_string(),
            description: "Audita bugs, seguridad, tests y calidad del código.".to_string(),
            system_prompt: "You are a strict Rust code reviewer. Find bugs, edge cases, and missing tests.".to_string(),
            model: Some("gemini-4-neon".to_string()),
            path: "builtin://reviewer".to_string(),
        },
    ];

    let mut dirs = vec![
        Path::new(workspace).join(".agents/agents"),
        Path::new(workspace).join(".orbit/agents"),
    ];
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        dirs.push(Path::new(&home).join(".gemini/config/agents"));
    }

    for dir in dirs {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Ok(raw) = fs::read_to_string(&p) {
                    if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                        let id = val
                            .get("id")
                            .and_then(|v| v.as_str())
                            .unwrap_or("custom")
                            .to_string();
                        out.push(CustomAgentDef {
                            name: val
                                .get("name")
                                .and_then(|v| v.as_str())
                                .unwrap_or(&id)
                                .to_string(),
                            id,
                            description: val
                                .get("description")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            system_prompt: val
                                .get("system_prompt")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            model: val.get("model").and_then(|v| v.as_str()).map(|s| s.to_string()),
                            path: p.display().to_string(),
                        });
                    }
                }
            }
        }
    }

    out
}
