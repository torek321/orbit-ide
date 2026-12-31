use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::security::permissions::EffectiveSecurity;
use crate::security::sandbox::run_sandboxed_command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookHandler {
    #[serde(rename = "type", default = "default_cmd_type")]
    pub kind: String,
    pub command: String,
    #[serde(default = "default_timeout")]
    pub timeout: u64,
}

fn default_cmd_type() -> String {
    "command".to_string()
}
fn default_timeout() -> u64 {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookMatcherGroup {
    #[serde(default)]
    pub matcher: String,
    #[serde(default)]
    pub hooks: Vec<HookHandler>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HookSpec {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(rename = "SessionStart", default)]
    pub session_start: Vec<HookHandler>,
    #[serde(rename = "PreToolUse", default)]
    pub pre_tool_use: Vec<HookMatcherGroup>,
    #[serde(rename = "PostToolUse", default)]
    pub post_tool_use: Vec<HookMatcherGroup>,
    #[serde(rename = "PreInvocation", default)]
    pub pre_invocation: Vec<HookHandler>,
    #[serde(rename = "PostInvocation", default)]
    pub post_invocation: Vec<HookHandler>,
    #[serde(rename = "Stop", default)]
    pub stop: Vec<HookHandler>,
}

fn default_true() -> bool {
    true
}

pub type HooksMap = HashMap<String, HookSpec>;

pub fn load_hooks(workspace: &str) -> HooksMap {
    let mut merged = HooksMap::new();
    let ws = Path::new(workspace);
    let mut candidates = vec![ws.join(".agents/hooks.json"), ws.join("_agents/hooks.json")];
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        candidates.push(Path::new(&home).join(".gemini/config/hooks.json"));
    }

    for path in candidates {
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(map) = serde_json::from_str::<HooksMap>(&raw) {
                for (k, v) in map {
                    merged.insert(k, v);
                }
            }
        }
    }
    merged
}

/// Pure-Rust matcher supporting `*`, empty, exact, alternation `a|b`, and prefix wildcard `foo.*`.
pub fn matches_tool_pattern(matcher: &str, tool_name: &str) -> bool {
    let m = matcher.trim();
    if m.is_empty() || m == "*" {
        return true;
    }
    for alt in m.split('|') {
        let pat = alt.trim();
        if pat == tool_name {
            return true;
        }
        if let Some(prefix) = pat.strip_suffix(".*") {
            if tool_name.starts_with(prefix) {
                return true;
            }
        } else if let Some(prefix) = pat.strip_suffix('*') {
            if tool_name.starts_with(prefix) {
                return true;
            }
        }
    }
    false
}

pub fn run_pre_tool_hooks(
    hooks: &HooksMap,
    workspace: &str,
    tool_name: &str,
    security: &EffectiveSecurity,
) -> Result<(), String> {
    for (name, spec) in hooks {
        if !spec.enabled {
            continue;
        }
        for group in &spec.pre_tool_use {
            if !matches_tool_pattern(&group.matcher, tool_name) {
                continue;
            }
            for h in &group.hooks {
                if h.kind != "command" || h.command.trim().is_empty() {
                    continue;
                }
                let mut scoped_sec = security.clone();
                scoped_sec.command_timeout_secs = h.timeout.max(3).min(60);
                let res = run_sandboxed_command(workspace, &h.command, &scoped_sec);
                if !res.ok {
                    return Err(format!("Hook '{name}' bloqueó {tool_name}: {}", res.output));
                }
            }
        }
    }
    Ok(())
}

pub fn run_post_tool_hooks(
    hooks: &HooksMap,
    workspace: &str,
    tool_name: &str,
    security: &EffectiveSecurity,
) -> Vec<String> {
    let mut notes = Vec::new();
    for (name, spec) in hooks {
        if !spec.enabled {
            continue;
        }
        for group in &spec.post_tool_use {
            if !matches_tool_pattern(&group.matcher, tool_name) {
                continue;
            }
            for h in &group.hooks {
                if h.kind != "command" || h.command.trim().is_empty() {
                    continue;
                }
                let mut scoped_sec = security.clone();
                scoped_sec.command_timeout_secs = h.timeout.max(3).min(60);
                let res = run_sandboxed_command(workspace, &h.command, &scoped_sec);
                if !res.output.trim().is_empty() {
                    notes.push(format!("[hook:{name}] {}", res.output.trim()));
                }
            }
        }
    }
    notes
}

pub fn count_hook_handlers(hooks: &HooksMap) -> usize {
    let mut count = 0;
    for s in hooks.values() {
        count += s.session_start.len() + s.pre_invocation.len() + s.post_invocation.len() + s.stop.len();
        for g in &s.pre_tool_use {
            count += g.hooks.len();
        }
        for g in &s.post_tool_use {
            count += g.hooks.len();
        }
    }
    count
}

#[allow(dead_code)]
pub fn parse_hooks_value(v: &Value) -> Result<HooksMap, String> {
    serde_json::from_value(v.clone()).map_err(|e| format!("Invalid hooks.json: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matcher_handles_wildcards_and_alternations() {
        assert!(matches_tool_pattern("*", "run_command"));
        assert!(matches_tool_pattern("", "read_file"));
        assert!(matches_tool_pattern("run_command", "run_command"));
        assert!(!matches_tool_pattern("run_command", "read_file"));
        assert!(matches_tool_pattern("run_command|write_file", "write_file"));
        assert!(matches_tool_pattern("mcp_.*", "mcp_sqlite_query"));
    }
}
