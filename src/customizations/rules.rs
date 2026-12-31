use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::types::RuleInfo;

const MAX_RULE_BYTES: usize = 24_000;

pub fn global_rules_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".gemini").join("config")
}

/// Discover GEMINI.md, AGENTS.md, and .agents/rules/*.md with deduplication and 24KB cap.
pub fn load_rules(workspace: &str) -> Vec<RuleInfo> {
    let mut rules = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let ws = Path::new(workspace);
    // Workspace root and .agents/rules/
    for file_name in ["GEMINI.md", "AGENTS.md"] {
        try_load_rule(&ws.join(file_name), "workspace", &mut seen, &mut rules);
    }
    for rel in [".agents/rules", "_agents/rules", ".agent/rules"] {
        let dir = ws.join(rel);
        if dir.is_dir() {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.extension().and_then(|e| e.to_str()) == Some("md") {
                        try_load_rule(&p, "workspace", &mut seen, &mut rules);
                    }
                }
            }
        }
    }

    // Global rules (~/.gemini/config/GEMINI.md, AGENTS.md, rules/*.md)
    let g = global_rules_dir();
    for file_name in ["GEMINI.md", "AGENTS.md"] {
        try_load_rule(&g.join(file_name), "global", &mut seen, &mut rules);
    }
    let gr = g.join("rules");
    if gr.is_dir() {
        if let Ok(entries) = fs::read_dir(gr) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("md") {
                    try_load_rule(&p, "global", &mut seen, &mut rules);
                }
            }
        }
    }

    rules.sort_by(|a, b| a.scope.cmp(&b.scope).then(a.name.cmp(&b.name)));
    rules
}

fn try_load_rule(
    path: &Path,
    scope: &str,
    seen: &mut HashSet<String>,
    out: &mut Vec<RuleInfo>,
) {
    if !path.is_file() {
        return;
    }
    let canon = path
        .canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string();
    if seen.contains(&canon) {
        return;
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return;
    };
    seen.insert(canon.clone());

    let (desc, truncated, content) = parse_and_cap_rule(&raw, MAX_RULE_BYTES);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "rule.md".to_string());

    out.push(RuleInfo {
        name,
        path: canon,
        scope: scope.to_string(),
        description: desc,
        content,
        truncated,
        active: true,
    });
}

pub fn parse_and_cap_rule(raw: &str, cap_bytes: usize) -> (String, bool, String) {
    let mut description = String::new();
    let normalized = raw.replace("\r\n", "\n");
    if let Some(rest) = normalized.strip_prefix("---\n") {
        if let Some(end) = rest.find("\n---") {
            let fm = &rest[..end];
            for line in fm.lines() {
                if let Some(v) = line
                    .strip_prefix("description:")
                    .or_else(|| line.strip_prefix("summary:"))
                {
                    description = v.trim().trim_matches('"').trim_matches('\'').to_string();
                }
            }
        }
    }

    if normalized.len() <= cap_bytes {
        return (description, false, normalized);
    }

    let mut out = String::new();
    for line in normalized.lines() {
        if out.len() + line.len() + 1 > cap_bytes {
            break;
        }
        out.push_str(line);
        out.push('\n');
    }
    (description, true, out)
}

pub fn build_active_rules_prompt(rules: &[RuleInfo]) -> String {
    let active: Vec<&RuleInfo> = rules.iter().filter(|r| r.active).collect();
    if active.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n\nActive Rules:\n");
    for r in active {
        out.push_str(&format!(
            "\n<rule name=\"{}\" scope=\"{}\">\n{}\n</rule>\n",
            r.name, r.scope, r.content
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_description_and_caps_on_line_boundary() {
        let mut s = String::from("---\ndescription: \"Coding rule\"\n---\n");
        for i in 0..50 {
            s.push_str(&format!("Line {i}: obey strict Rust rules.\n"));
        }
        let (desc, truncated, body) = parse_and_cap_rule(&s, 200);
        assert_eq!(desc, "Coding rule");
        assert!(truncated);
        assert!(body.len() <= 200);
        assert!(body.ends_with('\n'));
    }
}
