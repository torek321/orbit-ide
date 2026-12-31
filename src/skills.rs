use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::types::SkillInfo;

pub fn load_skills(roots: &[String]) -> Vec<SkillInfo> {
    let mut skills = Vec::new();
    let mut seen_paths = HashSet::new();

    for root in roots {
        let path = Path::new(root);
        if path.exists() {
            scan_dir(path, 0, 5, &mut seen_paths, &mut skills);
        }
    }

    skills.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    skills
}

fn scan_dir(
    dir: &Path,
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
                ".git" | "target" | "node_modules" | ".next" | "dist"
            ) {
                continue;
            }
            scan_dir(&path, depth + 1, max_depth, seen, out);
        } else if file_name == "SKILL.md" {
            let key = path.display().to_string();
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
                    body,
                    active: false,
                });
            }
        }
    }
}

pub fn parse_skill_md(path: &Path, raw: &str) -> (String, String, String) {
    let fallback_name = path
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "skill".to_string());

    if let Some(rest) = raw.strip_prefix("---\n") {
        if let Some(end_idx) = rest.find("\n---") {
            let frontmatter = &rest[..end_idx];
            let body = rest[end_idx + 4..].trim().to_string();
            let mut name = fallback_name;
            let mut description = String::new();

            for line in frontmatter.lines() {
                if let Some(val) = line.strip_prefix("name:") {
                    let clean = val.trim().trim_matches('"').trim_matches('\'');
                    if !clean.is_empty() {
                        name = clean.to_string();
                    }
                } else if let Some(val) = line.strip_prefix("description:") {
                    let clean = val.trim().trim_matches('"').trim_matches('\'');
                    if !clean.is_empty() {
                        description = clean.to_string();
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

pub fn build_active_skills_prompt(skills: &[SkillInfo]) -> String {
    let active: Vec<&SkillInfo> = skills.iter().filter(|s| s.active).collect();
    if active.is_empty() {
        return String::new();
    }

    let mut prompt = String::from("\n\nActive Skills:\n");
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
    prompt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_yaml_frontmatter() {
        let raw = "---\nname: demo-skill\ndescription: \"Test skill\"\n---\n# Hello\nBody text";
        let (name, desc, body) = parse_skill_md(Path::new("/tmp/x/SKILL.md"), raw);
        assert_eq!(name, "demo-skill");
        assert_eq!(desc, "Test skill");
        assert!(body.contains("Body text"));
    }
}
