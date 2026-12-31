use std::io::{BufRead, BufReader};
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

use reqwest::blocking::Client;
use serde_json::{json, Value};

use crate::customizations::hooks::{run_post_tool_hooks, run_pre_tool_hooks, HooksMap};
use crate::customizations::mcp::{McpConfigFile, McpToolInfo};
use crate::security::permissions::{Decision, EffectiveSecurity};
use crate::tools::{execute_tool, resolve_path, ToolContext};
use crate::types::{
    AgentEvent, ApprovalDecision, ApprovalRequest, ProviderConfig, QuestionRequest,
};

/// Execute a tool call honoring pre-tool hooks, security policy/grants, inline approval banners,
/// ask_question modals, and post-tool hooks.
pub fn dispatch_tool_safely(
    ctx: &ToolContext<'_>,
    hooks: &HooksMap,
    tool_name: &str,
    args: &Value,
) -> String {
    // Interactive question modal handled directly without subprocess execution
    if tool_name == "ask_question" {
        let question = args
            .get("question")
            .and_then(|v| v.as_str())
            .unwrap_or("¿Cómo deseas proceder?")
            .to_string();
        let options: Vec<String> = args
            .get("options")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let allow_multi = args
            .get("allow_multi")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let (reply_tx, reply_rx) = mpsc::channel();
        let _ = ctx
            .tx
            .send(AgentEvent::Status("Esperando respuesta del usuario...".into()));
        let _ = ctx.tx.send(AgentEvent::QuestionRequired(QuestionRequest {
            question,
            options,
            allow_multi,
            reply_tx,
        }));
        return match reply_rx.recv().ok().flatten() {
            Some(ans) => format!("Respuesta del usuario: {ans}"),
            None => "El usuario omitió la pregunta.".to_string(),
        };
    }

    // Check effective security decision
    let decision = match tool_name {
        "read_file" | "list_dir" | "create_dir" | "write_file" | "replace_file_content" => {
            let p = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let abs = resolve_path(ctx.workspace, p);
            ctx.security.evaluate_file_access(ctx.workspace, &abs, tool_name)
        }
        "run_command" => {
            let cmd = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
            ctx.security.evaluate_command(cmd)
        }
        other if other.starts_with("mcp__") => {
            let server_url = other
                .strip_prefix("mcp__")
                .and_then(|rest| rest.split_once("__"))
                .and_then(|(srv, _)| ctx.mcp_cfg.mcp_servers.get(srv))
                .and_then(|cfg| cfg.url.as_deref())
                .filter(|u| !u.trim().is_empty());
            if let Some(url) = server_url {
                let net_dec = ctx.security.evaluate_internet(url);
                if !matches!(net_dec, Decision::Allow) {
                    net_dec
                } else {
                    ctx.security.evaluate_tool_policy("mcp_call")
                }
            } else {
                ctx.security.evaluate_tool_policy("mcp_call")
            }
        }
        other => ctx.security.evaluate_tool_policy(other),
    };

    match decision {
        Decision::Deny(reason) => {
            return format!("Permiso denegado: {reason}");
        }
        Decision::Ask(reason) => {
            let args_pretty =
                serde_json::to_string_pretty(args).unwrap_or_else(|_| args.to_string());
            let (reply_tx, reply_rx) = mpsc::channel();
            let _ = ctx
                .tx
                .send(AgentEvent::Status(format!("Esperando aprobación para {tool_name}...")));
            let _ = ctx.tx.send(AgentEvent::ApprovalRequired(ApprovalRequest {
                tool_name: tool_name.to_string(),
                reason,
                arguments: args_pretty,
                reply_tx,
            }));
            match reply_rx.recv().unwrap_or(ApprovalDecision::Deny) {
                ApprovalDecision::AllowOnce | ApprovalDecision::AllowAlwaysInProject => {}
                ApprovalDecision::Deny => {
                    return format!("Permiso denegado por el usuario para '{tool_name}'.");
                }
            }
        }
        Decision::Allow => {}
    }

    // Pre-tool lifecycle hooks
    if let Err(blocked) = run_pre_tool_hooks(hooks, ctx.workspace, tool_name, ctx.security) {
        return blocked;
    }

    let _ = ctx.tx.send(AgentEvent::Status(format!("Ejecutando {tool_name}...")));
    let exec = execute_tool(ctx, tool_name, args);
    let mut output = exec.record.output.clone();

    let _ = ctx.tx.send(AgentEvent::ToolExecuted(exec.record));
    if let Some(art) = exec.artifact {
        let _ = ctx.tx.send(AgentEvent::ArtifactCreated(art));
    }
    if let Some(mf) = exec.modified_file {
        let _ = ctx.tx.send(AgentEvent::ModifiedFile(mf));
    }
    if let Some(steps) = exec.steps {
        let _ = ctx.tx.send(AgentEvent::StepUpdate(steps));
    }

    // Post-tool lifecycle hooks
    let hook_notes = run_post_tool_hooks(hooks, ctx.workspace, tool_name, ctx.security);
    if !hook_notes.is_empty() {
        output.push_str("\n\n");
        output.push_str(&hook_notes.join("\n"));
    }

    output
}

pub struct AgentTurnParams {
    pub session_id: String,
    pub config: ProviderConfig,
    pub security: EffectiveSecurity,
    pub workspace: String,
    pub system_prompt: String,
    pub history: Vec<crate::types::ChatMessage>,
    pub user_input: String,
    pub attachments: Vec<crate::types::Attachment>,
    pub hooks: HooksMap,
    pub tasks: crate::agent::tasks::TaskManager,
    pub subagents: crate::agent::subagents::SubagentManager,
    pub mcp_cfg: McpConfigFile,
    pub mcp_tools: Vec<McpToolInfo>,
    pub tx: Sender<AgentEvent>,
}

pub fn run_agent_turn(params: AgentTurnParams) {
    crate::provider::run_provider_turn(params);
}

#[allow(dead_code)]
pub fn read_sse_events<R: std::io::Read>(reader: R, mut on_data: impl FnMut(&str)) {
    let buf = BufReader::new(reader);
    for line in buf.lines().map_while(Result::ok) {
        if let Some(data) = line.strip_prefix("data:") {
            let payload = data.trim();
            if !payload.is_empty() && payload != "[DONE]" {
                on_data(payload);
            }
        }
    }
}

#[allow(dead_code)]
pub fn make_http_client(timeout_secs: u64) -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))
}

#[allow(dead_code)]
pub fn elapsed_secs(start: Instant) -> f32 {
    start.elapsed().as_secs_f32()
}

#[allow(dead_code)]
pub fn local_slash_args(trimmed: &str) -> Option<(&'static str, Value)> {
    if let Some(rest) = trimmed.strip_prefix("/ls") {
        let p = rest.trim();
        Some(("list_dir", json!({ "path": if p.is_empty() { "." } else { p } })))
    } else if let Some(rest) = trimmed.strip_prefix("/read ") {
        Some(("read_file", json!({ "path": rest.trim() })))
    } else if let Some(rest) = trimmed.strip_prefix("/search ") {
        Some(("search_text", json!({ "query": rest.trim(), "path": "." })))
    } else if let Some(rest) = trimmed.strip_prefix("/run ") {
        Some(("run_command", json!({ "command": rest.trim() })))
    } else {
        None
    }
}
