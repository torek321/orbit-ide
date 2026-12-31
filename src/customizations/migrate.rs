use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct MigrationReportItem {
    pub scope: String,
    pub name: String,
    pub source: PathBuf,
    pub target: PathBuf,
    pub status: String,
}

/// Discover legacy workflows, idempotently convert them to SKILL.md, and archive originals as .md.bak.
pub fn migrate_legacy_workflows(workspace: &str) -> Vec<MigrationReportItem> {
    let mut reports = Vec::new();
    let mut pairs: Vec<(String, PathBuf, PathBuf)> = Vec::new();

    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        let base = PathBuf::from(home).join(".gemini").join("config");
        pairs.push((
            "global".to_string(),
            base.join("global_workflows"),
            base.join("skills"),
        ));
        pairs.push((
            "global".to_string(),
            base.join("workflows"),
            base.join("skills"),
        ));
    }

    let ws = Path::new(workspace);
    for folder in [".agents", "_agents", ".agent", "_agent"] {
        pairs.push((
            "workspace".to_string(),
            ws.join(folder).join("workflows"),
            ws.join(folder).join("skills"),
        ));
    }

    for (scope, src_dir, dst_skills_dir) in pairs {
        let Ok(entries) = fs::read_dir(&src_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let src = entry.path();
            if src.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let stem = match src.file_stem().and_then(|s| s.to_str()) {
                Some(s) if !s.is_empty() => s.to_string(),
                _ => continue,
            };
            let target_dir = dst_skills_dir.join(&stem);
            let target = target_dir.join("SKILL.md");

            let status = if target.exists() {
                archive_as_bak(&src);
                "Already Migrated (archived .md.bak)".to_string()
            } else {
                match fs::read_to_string(&src) {
                    Ok(raw) => {
                        let converted = convert_workflow_to_skill_md(&stem, &raw);
                        if fs::create_dir_all(&target_dir).is_ok()
                            && fs::write(&target, converted).is_ok()
                        {
                            archive_as_bak(&src);
                            "Migrated".to_string()
                        } else {
                            "Error writing SKILL.md".to_string()
                        }
                    }
                    Err(e) => format!("Read error: {e}"),
                }
            };

            reports.push(MigrationReportItem {
                scope: scope.clone(),
                name: stem,
                source: src,
                target,
                status,
            });
        }
    }

    reports
}

fn archive_as_bak(src: &Path) {
    let bak = src.with_extension("md.bak");
    if !bak.exists() {
        let _ = fs::rename(src, bak);
    }
}

pub fn convert_workflow_to_skill_md(name: &str, raw: &str) -> String {
    let normalized = raw.replace("\r\n", "\n");
    let (existing_desc, body) = if let Some(rest) = normalized.strip_prefix("---\n") {
        if let Some(end) = rest.find("\n---") {
            let fm = &rest[..end];
            let mut desc = String::new();
            for line in fm.lines() {
                if let Some(v) = line.strip_prefix("description:") {
                    desc = v.trim().trim_matches('"').trim_matches('\'').to_string();
                }
            }
            (desc, rest[end + 4..].trim().to_string())
        } else {
            (String::new(), normalized.trim().to_string())
        }
    } else {
        (String::new(), normalized.trim().to_string())
    };

    let desc = if !existing_desc.is_empty() {
        existing_desc
    } else {
        body.lines()
            .map(|l| l.trim().trim_start_matches('#').trim())
            .find(|l| !l.is_empty())
            .unwrap_or("Migrated legacy workflow")
            .chars()
            .take(120)
            .collect()
    };

    format!(
        "---\nname: {name}\ndescription: \"{}\"\n---\n\n{}\n",
        desc.replace('"', "'"),
        body
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_and_migrates_idempotently() {
        let tmp = std::env::temp_dir().join(format!("orbit_migrate_{}", uuid::Uuid::new_v4()));
        let wf_dir = tmp.join(".agents/workflows");
        fs::create_dir_all(&wf_dir).unwrap();
        let wf_file = wf_dir.join("deploy-check.md");
        fs::write(&wf_file, "# Deploy Check\nRun cargo test before shipping.").unwrap();

        let first = migrate_legacy_workflows(&tmp.display().to_string());
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].status, "Migrated");

        let skill_file = tmp.join(".agents/skills/deploy-check/SKILL.md");
        assert!(skill_file.exists());
        assert!(wf_dir.join("deploy-check.md.bak").exists());
        let skill_text = fs::read_to_string(&skill_file).unwrap();
        assert!(skill_text.contains("name: deploy-check"));
        assert!(skill_text.contains("Run cargo test before shipping."));

        // Second run should find nothing pending
        let second = migrate_legacy_workflows(&tmp.display().to_string());
        assert!(second.is_empty());

        let _ = fs::remove_dir_all(&tmp);
    }
}
