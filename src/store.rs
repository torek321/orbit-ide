use std::fs;
use std::path::PathBuf;

use crate::types::{AppStateData, Artifact, Project};

pub fn orbit_home_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".orbit-ide")
}

pub fn state_file_path() -> PathBuf {
    orbit_home_dir().join("state.json")
}

pub fn artifacts_dir(session_id: &str) -> PathBuf {
    orbit_home_dir().join("artifacts").join(session_id)
}

pub fn load_state(default_workspace: String) -> AppStateData {
    let path = state_file_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut data) = serde_json::from_str::<AppStateData>(&raw) {
            migrate_legacy_fields(&mut data, &default_workspace);
            return data;
        }
    }
    AppStateData::default_with_workspace(default_workspace)
}

fn migrate_legacy_fields(data: &mut AppStateData, default_workspace: &str) {
    if let Some(legacy_perm) = data.permissions.take() {
        data.security.tool_policy = legacy_perm;
    }
    if data.workspace.trim().is_empty() {
        data.workspace = default_workspace.to_string();
    }
    if data.projects.is_empty() {
        let name = std::path::Path::new(&data.workspace)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Workspace".to_string());
        let project = Project::new(name, &data.workspace);
        data.active_project_id = Some(project.id.clone());
        data.projects.push(project);
    }
    if data.active_project_id.is_none() {
        data.active_project_id = data.projects.first().map(|p| p.id.clone());
    }
    if data.conversation_width < 480.0 {
        data.conversation_width = 920.0;
    }
}

pub fn save_state(state: &AppStateData) -> Result<(), String> {
    let path = state_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create_dir_all failed: {e}"))?;
    }
    let json =
        serde_json::to_string_pretty(state).map_err(|e| format!("serialize failed: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("write failed: {e}"))
}

pub fn persist_artifact_file(session_id: &str, artifact: &Artifact) -> Option<PathBuf> {
    let dir = artifacts_dir(session_id);
    if fs::create_dir_all(&dir).is_err() {
        return None;
    }
    let safe_title: String = artifact
        .title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    let ext = if artifact.diff.is_some() { "diff" } else { "md" };
    let file_path = dir.join(format!("{}_{}.{ext}", safe_title, &artifact.id[..8.min(artifact.id.len())]));
    let body = artifact.diff.as_deref().unwrap_or(&artifact.content);
    fs::write(&file_path, body).ok()?;
    Some(file_path)
}
