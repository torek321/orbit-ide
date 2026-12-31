use std::fs;
use std::path::PathBuf;

use crate::types::AppStateData;

pub fn state_file_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".orbit-ide").join("state.json")
}

pub fn load_state(default_workspace: String) -> AppStateData {
    let path = state_file_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(data) = serde_json::from_str::<AppStateData>(&raw) {
            return data;
        }
    }
    AppStateData::default_with_workspace(default_workspace)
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
