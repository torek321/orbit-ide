use crate::security::permissions::EffectiveSecurity;
use crate::security::sandbox::run_sandboxed_command;

#[derive(Debug, Clone)]
pub struct TerminalEntry {
    pub command: String,
    pub ok: bool,
    pub output: String,
}

#[derive(Debug, Clone, Default)]
pub struct TerminalState {
    pub input: String,
    pub history: Vec<TerminalEntry>,
    pub command_history: Vec<String>,
    pub history_cursor: Option<usize>,
}

impl TerminalState {
    pub fn execute(&mut self, workspace: &str, security: &EffectiveSecurity) {
        let cmd = self.input.trim().to_string();
        if cmd.is_empty() {
            return;
        }
        self.input.clear();
        self.command_history.push(cmd.clone());
        self.history_cursor = None;

        let res = run_sandboxed_command(workspace, &cmd, security);
        self.history.push(TerminalEntry {
            command: cmd,
            ok: res.ok,
            output: res.output,
        });
    }

    pub fn summary_for_mention(&self) -> String {
        let mut out = String::from("Terminal output:\n");
        for e in self.history.iter().rev().take(5).rev() {
            out.push_str(&format!("$ {}\n{}\n", e.command, e.output));
        }
        out
    }
}
