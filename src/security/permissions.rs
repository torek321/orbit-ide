use std::path::Path;

use crate::types::{AccessPolicy, PermissionGrant, PermissionMode, SecurityOverrides, SecurityPolicy};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Ask(String),
    Deny(String),
}

#[derive(Debug, Clone)]
pub struct EffectiveSecurity {
    pub tool_policy: PermissionMode,
    pub non_workspace_access: AccessPolicy,
    pub internet_policy: AccessPolicy,
    pub sandbox_enabled: bool,
    pub command_timeout_secs: u64,
    pub command_allowlist: Vec<String>,
    pub command_denylist: Vec<String>,
    pub grants: Vec<PermissionGrant>,
}

impl EffectiveSecurity {
    pub fn resolve(global: &SecurityPolicy, overrides: Option<&SecurityOverrides>) -> Self {
        let mut grants = global.permission_grants.clone();
        if let Some(ov) = overrides {
            grants.extend(ov.permission_grants.clone());
        }
        Self {
            tool_policy: overrides
                .and_then(|o| o.tool_policy)
                .unwrap_or(global.tool_policy),
            non_workspace_access: overrides
                .and_then(|o| o.non_workspace_access)
                .unwrap_or(global.non_workspace_access),
            internet_policy: overrides
                .and_then(|o| o.internet_policy)
                .unwrap_or(global.internet_policy),
            sandbox_enabled: overrides
                .and_then(|o| o.sandbox_enabled)
                .unwrap_or(global.sandbox_enabled),
            command_timeout_secs: global.command_timeout_secs.max(5),
            command_allowlist: global.command_allowlist.clone(),
            command_denylist: global.command_denylist.clone(),
            grants,
        }
    }

    pub fn is_command_denied(&self, cmd: &str) -> Option<String> {
        let low = cmd.to_lowercase();
        for pattern in &self.command_denylist {
            let p = pattern.trim().to_lowercase();
            if !p.is_empty() && low.contains(&p) {
                return Some(format!("Comando bloqueado por denylist: '{pattern}'"));
            }
        }
        None
    }

    pub fn is_command_allowlisted(&self, cmd: &str) -> bool {
        let trimmed = cmd.trim().to_lowercase();
        self.command_allowlist.iter().any(|prefix| {
            let p = prefix.trim().to_lowercase();
            !p.is_empty() && trimmed.starts_with(&p)
        })
    }

    pub fn matching_grant(&self, tool: &str, target: &str) -> Option<bool> {
        for grant in self.grants.iter().rev() {
            if grant.tool == tool || grant.tool == "*" {
                if grant.pattern == "*" || target.contains(&grant.pattern) {
                    return Some(grant.allow);
                }
            }
        }
        None
    }

    pub fn evaluate_file_access(&self, workspace: &str, target: &Path, tool: &str) -> Decision {
        let ws = Path::new(workspace);
        let outside = if target.is_absolute() {
            let norm_ws = strip_windows_verbatim(
                &ws.canonicalize().unwrap_or_else(|_| ws.to_path_buf()),
            );
            let norm_target = strip_windows_verbatim(
                &target
                    .canonicalize()
                    .unwrap_or_else(|_| target.to_path_buf()),
            );
            !Path::new(&norm_target).starts_with(Path::new(&norm_ws))
        } else {
            let s = target.to_string_lossy();
            s.contains("..")
        };

        if let Some(allowed) = self.matching_grant(tool, &target.to_string_lossy()) {
            return if allowed {
                Decision::Allow
            } else {
                Decision::Deny(format!("Bloqueado por regla de permiso para {tool}"))
            };
        }

        // In Turbo mode, execute all permitted reads/writes/dirs automatically without prompting.
        if self.tool_policy == PermissionMode::Turbo {
            return Decision::Allow;
        }

        if outside {
            return match self.non_workspace_access {
                AccessPolicy::Allow => self.evaluate_tool_policy(tool),
                AccessPolicy::Ask => Decision::Ask(format!(
                    "Acceso fuera del workspace: {}",
                    target.display()
                )),
                AccessPolicy::Deny => Decision::Deny(format!(
                    "Acceso fuera del workspace denegado por política: {}",
                    target.display()
                )),
            };
        }

        self.evaluate_tool_policy(tool)
    }

    pub fn evaluate_command(&self, cmd: &str) -> Decision {
        if let Some(reason) = self.is_command_denied(cmd) {
            return Decision::Deny(reason);
        }
        if let Some(allowed) = self.matching_grant("run_command", cmd) {
            return if allowed {
                Decision::Allow
            } else {
                Decision::Deny("Comando bloqueado por regla de permiso".to_string())
            };
        }
        if self.is_command_allowlisted(cmd) {
            return Decision::Allow;
        }
        match self.tool_policy {
            PermissionMode::Turbo => Decision::Allow,
            PermissionMode::ProceedInSandbox => {
                if self.sandbox_enabled {
                    Decision::Allow
                } else {
                    Decision::Ask("Sandbox desactivado; requiere aprobación.".to_string())
                }
            }
            PermissionMode::Default | PermissionMode::AskReview => {
                Decision::Ask("Ejecución de comando de terminal".to_string())
            }
        }
    }

    pub fn evaluate_internet(&self, target_url: &str) -> Decision {
        if let Some(allowed) = self.matching_grant("internet", target_url) {
            return if allowed {
                Decision::Allow
            } else {
                Decision::Deny(format!("Acceso a red denegado para {target_url}"))
            };
        }
        match self.internet_policy {
            AccessPolicy::Allow => Decision::Allow,
            AccessPolicy::Ask => Decision::Ask(format!("Acceso a red requerido: {target_url}")),
            AccessPolicy::Deny => Decision::Deny(format!(
                "Acceso a Internet bloqueado por política: {target_url}"
            )),
        }
    }

    pub fn evaluate_tool_policy(&self, tool: &str) -> Decision {
        if tool == "update_steps" || tool == "ask_question" {
            return Decision::Allow;
        }
        match self.tool_policy {
            PermissionMode::Turbo => Decision::Allow,
            PermissionMode::ProceedInSandbox => {
                if matches!(
                    tool,
                    "read_file"
                        | "list_dir"
                        | "search_text"
                        | "write_file"
                        | "replace_file_content"
                        | "create_dir"
                ) {
                    Decision::Allow
                } else {
                    Decision::Ask(format!("Confirmar ejecución de {tool}"))
                }
            }
            PermissionMode::Default => {
                if matches!(
                    tool,
                    "write_file" | "replace_file_content" | "run_command" | "mcp_call"
                ) {
                    Decision::Ask(format!("Operación sensible: {tool}"))
                } else {
                    Decision::Allow
                }
            }
            PermissionMode::AskReview => Decision::Ask(format!("Revisión requerida: {tool}")),
        }
    }
}

pub fn strip_windows_verbatim(path: &Path) -> String {
    let s = path.to_string_lossy();
    s.strip_prefix(r"\\?\")
        .unwrap_or(&s)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_project_overrides_over_global() {
        let global = SecurityPolicy {
            tool_policy: PermissionMode::AskReview,
            non_workspace_access: AccessPolicy::Deny,
            internet_policy: AccessPolicy::Ask,
            sandbox_enabled: true,
            command_timeout_secs: 30,
            command_allowlist: vec!["cargo test".to_string()],
            command_denylist: vec!["rm -rf /".to_string()],
            permission_grants: vec![],
        };
        let ov = SecurityOverrides {
            tool_policy: Some(PermissionMode::Turbo),
            non_workspace_access: Some(AccessPolicy::Allow),
            internet_policy: None,
            sandbox_enabled: Some(false),
            permission_grants: vec![PermissionGrant {
                tool: "run_command".to_string(),
                pattern: "dangerous".to_string(),
                allow: false,
            }],
        };

        let eff = EffectiveSecurity::resolve(&global, Some(&ov));
        assert_eq!(eff.tool_policy, PermissionMode::Turbo);
        assert_eq!(eff.non_workspace_access, AccessPolicy::Allow);
        assert_eq!(eff.internet_policy, AccessPolicy::Ask);
        assert!(!eff.sandbox_enabled);
        assert!(matches!(eff.evaluate_command("rm -rf / foo"), Decision::Deny(_)));
        assert!(matches!(eff.evaluate_command("cargo test --all"), Decision::Allow));
        assert!(matches!(eff.evaluate_command("run dangerous op"), Decision::Deny(_)));
    }

    #[test]
    fn sandbox_policy_allows_when_enabled() {
        let mut policy = SecurityPolicy::default();
        policy.tool_policy = PermissionMode::ProceedInSandbox;
        policy.sandbox_enabled = true;
        let eff = EffectiveSecurity::resolve(&policy, None);
        assert!(matches!(eff.evaluate_command("echo hi"), Decision::Allow));

        policy.sandbox_enabled = false;
        let eff2 = EffectiveSecurity::resolve(&policy, None);
        assert!(matches!(eff2.evaluate_command("echo hi"), Decision::Ask(_)));
    }

    #[test]
    fn non_workspace_path_is_enforced() {
        let mut policy = SecurityPolicy::default();
        policy.non_workspace_access = AccessPolicy::Deny;
        let eff = EffectiveSecurity::resolve(&policy, None);
        assert!(matches!(
            eff.evaluate_file_access("/tmp/my_ws", Path::new("/etc/passwd"), "read_file"),
            Decision::Deny(_)
        ));
    }

    #[test]
    fn internet_policy_is_enforced() {
        let mut policy = SecurityPolicy::default();
        policy.internet_policy = AccessPolicy::Deny;
        let eff = EffectiveSecurity::resolve(&policy, None);
        assert!(matches!(
            eff.evaluate_internet("https://example.com/mcp"),
            Decision::Deny(_)
        ));

        let ov = SecurityOverrides {
            permission_grants: vec![PermissionGrant {
                tool: "internet".to_string(),
                pattern: "example.com".to_string(),
                allow: true,
            }],
            ..Default::default()
        };
        let eff_grant = EffectiveSecurity::resolve(&policy, Some(&ov));
        assert!(matches!(
            eff_grant.evaluate_internet("https://example.com/mcp"),
            Decision::Allow
        ));
        assert!(matches!(
            eff_grant.evaluate_internet("https://other.org/mcp"),
            Decision::Deny(_)
        ));
    }

    #[test]
    fn strips_windows_verbatim_prefix() {
        assert_eq!(
            strip_windows_verbatim(Path::new(r"\\?\C:\Users\demo\proj")),
            r"C:\Users\demo\proj"
        );
        assert_eq!(
            strip_windows_verbatim(Path::new("/home/demo/proj")),
            "/home/demo/proj"
        );
    }

    #[test]
    fn all_four_permission_modes_work_strictly() {
        let mut policy = SecurityPolicy::default();
        policy.non_workspace_access = AccessPolicy::Ask;

        // Turbo: allows reads, writes, create_dir, commands, AND outside-workspace paths
        policy.tool_policy = PermissionMode::Turbo;
        let turbo = EffectiveSecurity::resolve(&policy, None);
        assert!(matches!(turbo.evaluate_file_access("/ws", Path::new("/other/a.txt"), "write_file"), Decision::Allow));
        assert!(matches!(turbo.evaluate_command("echo ok"), Decision::Allow));
        assert!(matches!(turbo.evaluate_command("rm -rf /"), Decision::Deny(_)));

        // AskReview: asks for everything (except update_steps/ask_question)
        policy.tool_policy = PermissionMode::AskReview;
        let ask = EffectiveSecurity::resolve(&policy, None);
        assert!(matches!(ask.evaluate_file_access("/ws", Path::new("/ws/a.txt"), "read_file"), Decision::Ask(_)));
        assert!(matches!(ask.evaluate_tool_policy("update_steps"), Decision::Allow));

        // Default: allows read_file/list_dir/create_dir inside ws, asks on write/run_command
        policy.tool_policy = PermissionMode::Default;
        let def = EffectiveSecurity::resolve(&policy, None);
        assert!(matches!(def.evaluate_file_access("/ws", Path::new("/ws/a.txt"), "read_file"), Decision::Allow));
        assert!(matches!(def.evaluate_file_access("/ws", Path::new("/ws/sub"), "create_dir"), Decision::Allow));
        assert!(matches!(def.evaluate_file_access("/ws", Path::new("/ws/a.txt"), "write_file"), Decision::Ask(_)));
        assert!(matches!(def.evaluate_command("echo hi"), Decision::Ask(_)));

        // ProceedInSandbox: allows file ops + sandboxed commands inside ws
        policy.tool_policy = PermissionMode::ProceedInSandbox;
        policy.sandbox_enabled = true;
        let sb = EffectiveSecurity::resolve(&policy, None);
        assert!(matches!(sb.evaluate_file_access("/ws", Path::new("/ws/a.txt"), "write_file"), Decision::Allow));
        assert!(matches!(sb.evaluate_command("echo hi"), Decision::Allow));
    }
}
