use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::types::SkillInfo;

pub fn global_skills_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".gemini").join("config").join("skills")
}

/// Discover skills with precedence: workspace > explicit roots > global > built-in templates.
pub fn load_skills_with_precedence(workspace: &str, extra_roots: &[String]) -> Vec<SkillInfo> {
    let mut by_name: HashMap<String, SkillInfo> = HashMap::new();
    let mut seen_paths: HashSet<String> = HashSet::new();

    // 1. Lowest priority: built-in templates
    for s in builtin_skills() {
        by_name.insert(s.name.to_lowercase(), s);
    }

    // 2. Global discovery (~/.gemini/config/skills & ~/.orbit-ide/skills)
    let g_dir = global_skills_dir();
    if g_dir.exists() {
        for s in scan_skill_root(&g_dir, "global", &mut seen_paths) {
            by_name.insert(s.name.to_lowercase(), s);
        }
    }

    // 3. Extra configured roots (e.g. app-cloning-tools)
    for root in extra_roots {
        let p = Path::new(root);
        if p.exists() {
            for s in scan_skill_root(p, "config", &mut seen_paths) {
                by_name.insert(s.name.to_lowercase(), s);
            }
        }
    }

    // 4. Highest priority: workspace project discovery (.agents/skills, _agents/skills, .agent/skills)
    let ws = Path::new(workspace);
    for rel in [
        ".agents/skills",
        "_agents/skills",
        ".agent/skills",
        "_agent/skills",
    ] {
        let p = ws.join(rel);
        if p.exists() {
            for s in scan_skill_root(&p, "workspace", &mut seen_paths) {
                by_name.insert(s.name.to_lowercase(), s);
            }
        }
    }

    let mut list: Vec<SkillInfo> = by_name.into_values().collect();
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list
}

fn scan_skill_root(dir: &Path, scope: &str, seen: &mut HashSet<String>) -> Vec<SkillInfo> {
    let mut out = Vec::new();
    scan_dir(dir, scope, 0, 3, seen, &mut out);
    out
}

fn scan_dir(
    dir: &Path,
    scope: &str,
    depth: usize,
    max_depth: usize,
    seen: &mut HashSet<String>,
    out: &mut Vec<SkillInfo>,
) {
    if depth > max_depth {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_string();

        if path.is_dir() {
            if matches!(
                file_name.as_str(),
                ".git"
                    | "target"
                    | "node_modules"
                    | ".next"
                    | "dist"
                    | "build"
                    | "AppData"
                    | ".cargo"
                    | ".rustup"
                    | ".cache"
                    | ".local"
                    | ".npm"
                    | ".nuget"
                    | ".vscode"
                    | "OneDrive"
                    | "Downloads"
                    | "Pictures"
                    | "Videos"
                    | "Music"
                    | "Favorites"
                    | "Links"
                    | "Saved Games"
                    | "Contacts"
                    | "Searches"
                    | "Library"
                    | "scoop"
                    | "go"
            ) {
                continue;
            }
            scan_dir(&path, scope, depth + 1, max_depth, seen, out);
        } else if file_name == "SKILL.md" {
            let key = path
                .canonicalize()
                .unwrap_or_else(|_| path.clone())
                .display()
                .to_string();
            if seen.contains(&key) {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&path) {
                seen.insert(key.clone());
                let (name, description, body) = parse_skill_md(&path, &raw);
                out.push(SkillInfo {
                    name,
                    description,
                    path: key,
                    scope: scope.to_string(),
                    body,
                    active: false,
                    is_builtin: false,
                });
            }
        }
    }
}

/// Parse SKILL.md supporting single-line and multi-line folded YAML frontmatter (`>-`, `|`).
pub fn parse_skill_md(path: &Path, raw: &str) -> (String, String, String) {
    let fallback_name = path
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "skill".to_string());

    let normalized = raw.replace("\r\n", "\n");
    if let Some(rest) = normalized.strip_prefix("---\n") {
        if let Some(end_idx) = rest.find("\n---") {
            let frontmatter = &rest[..end_idx];
            let body = rest[end_idx + 4..].trim().to_string();
            let mut name = fallback_name;
            let mut description = String::new();
            let mut lines = frontmatter.lines().peekable();

            while let Some(line) = lines.next() {
                if let Some(val) = line.strip_prefix("name:") {
                    let clean = val.trim().trim_matches('"').trim_matches('\'');
                    if !clean.is_empty() {
                        name = clean.to_string();
                    }
                } else if let Some(val) = line.strip_prefix("description:") {
                    let trimmed = val.trim();
                    if matches!(trimmed, ">-" | ">" | "|-" | "|") {
                        let mut parts = Vec::new();
                        while let Some(next_line) = lines.peek() {
                            if next_line.starts_with(' ') || next_line.starts_with('\t') {
                                parts.push(next_line.trim());
                                lines.next();
                            } else {
                                break;
                            }
                        }
                        description = parts.join(" ");
                    } else {
                        let clean = trimmed.trim_matches('"').trim_matches('\'');
                        if !clean.is_empty() {
                            description = clean.to_string();
                        }
                    }
                }
            }

            return (name, description, body);
        }
    }

    (
        fallback_name,
        "Skill sin frontmatter YAML".to_string(),
        raw.trim().to_string(),
    )
}

pub fn create_skill_file(
    workspace: &str,
    name: &str,
    description: &str,
    body: &str,
) -> Result<PathBuf, String> {
    let safe: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    if safe.is_empty() {
        return Err("Nombre de skill vacío".to_string());
    }
    let dir = Path::new(workspace).join(".agents").join("skills").join(&safe);
    fs::create_dir_all(&dir).map_err(|e| format!("create_dir_all failed: {e}"))?;
    let file = dir.join("SKILL.md");
    let content = format!(
        "---\nname: {safe}\ndescription: \"{}\"\n---\n\n{}\n",
        description.replace('"', "'"),
        body.trim()
    );
    fs::write(&file, content).map_err(|e| format!("write failed: {e}"))?;
    Ok(file)
}

pub fn build_active_skills_prompt(skills: &[SkillInfo]) -> String {
    let mut prompt = String::new();
    let inactive: Vec<&SkillInfo> = skills.iter().filter(|s| !s.active && !s.is_builtin).collect();
    if !inactive.is_empty() {
        prompt.push_str("\n\nAvailable Skills (metadata only):\n");
        for s in inactive.iter().take(25) {
            prompt.push_str(&format!("- `{}`: {}\n", s.name, s.description));
        }
    }

    let active: Vec<&SkillInfo> = skills.iter().filter(|s| s.active).collect();
    if !active.is_empty() {
        prompt.push_str("\n\nActive Skills:\n");
        for s in active {
            let excerpt = if s.body.len() > 6_000 {
                format!("{}...\n[truncated]", &s.body[..6_000])
            } else {
                s.body.clone()
            };
            prompt.push_str(&format!(
                "\n<skill name=\"{}\">\n{}\n</skill>\n",
                s.name, excerpt
            ));
        }
    }
    prompt
}

pub fn builtin_skills() -> Vec<SkillInfo> {
    vec![
        SkillInfo {
            name: "plan-and-verify".to_string(),
            description: "Plan changes step-by-step with update_steps before editing code.".to_string(),
            path: "builtin://plan-and-verify".to_string(),
            scope: "builtin".to_string(),
            body: "# Plan & Verify\n1. Inspect relevant files first.\n2. Update checklist with update_steps.\n3. Apply minimal clean edits.\n4. Run checks/tests and report results.".to_string(),
            active: false,
            is_builtin: true,
        },
        SkillInfo {
            name: "rust-quality".to_string(),
            description: "Enforce clean idiomatic Rust with unit tests and zero compiler warnings.".to_string(),
            path: "builtin://rust-quality".to_string(),
            scope: "builtin".to_string(),
            body: "# Rust Quality\n- Keep modules cohesive and idiomatic.\n- Write deterministic unit tests.\n- Verify `cargo check` and `cargo test` pass cleanly.".to_string(),
            active: false,
            is_builtin: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_and_multiline_yaml_frontmatter() {
        let raw = "---\nname: demo-skill\ndescription: \"Test skill\"\n---\n# Hello\nBody text";
        let (name, desc, body) = parse_skill_md(Path::new("/tmp/x/SKILL.md"), raw);
        assert_eq!(name, "demo-skill");
        assert_eq!(desc, "Test skill");
        assert!(body.contains("Body text"));

        let multi = "---\nname: multi-skill\ndescription: >-\n  First line\n  second line\n---\nInstructions";
        let (n2, d2, b2) = parse_skill_md(Path::new("/tmp/m/SKILL.md"), multi);
        assert_eq!(n2, "multi-skill");
        assert_eq!(d2, "First line second line");
        assert_eq!(b2, "Instructions");
    }
}
