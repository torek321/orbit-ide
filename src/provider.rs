use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

use reqwest::blocking::Client;
use serde_json::{json, Value};

use crate::tools::{anthropic_tool_schemas, execute_tool, gemini_tool_schemas, openai_tool_schemas};
use crate::types::{
    model_context_window, AgentEvent, ApprovalRequest, ChatMessage, PermissionMode,
    ProviderConfig, ProviderKind, Role, UsageMetrics,
};

pub fn run_agent_turn(
    config: ProviderConfig,
    permissions: PermissionMode,
    workspace: String,
    system_prompt: String,
    history: Vec<ChatMessage>,
    user_input: String,
    tx: Sender<AgentEvent>,
) {
    // Built-in local slash commands work even without an API key
    if let Some(result) = try_local_slash_command(permissions, &workspace, &user_input, &tx) {
        let _ = tx.send(AgentEvent::Finished(result));
        return;
    }

    if config.kind != ProviderKind::Ollama && config.api_key.trim().is_empty() {
        let msg = format!(
            "No hay API key configurada para **{}**.\n\n\
             Puedes:\n\
             1. Abrir **Ajustes** y pegar tu API key (o cambiar a **Ollama Local**).\n\
             2. O probar ya mismo las herramientas locales con comandos rápidos:\n\
             - `/ls .`\n\
             - `/read Cargo.toml`\n\
             - `/search fn main`\n\
             - `/run cargo --version`",
            config.kind.label()
        );
        let _ = tx.send(AgentEvent::MessageAdded(ChatMessage::new(Role::Assistant, msg)));
        let _ = tx.send(AgentEvent::Finished(Ok(())));
        return;
    }

    let client = match Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(AgentEvent::Finished(Err(format!("HTTP client error: {e}"))));
            return;
        }
    };

    let res = match config.kind {
        ProviderKind::OpenAiCompatible | ProviderKind::Ollama => run_openai_loop(
            &client,
            &config,
            permissions,
            &workspace,
            &system_prompt,
            &history,
            &user_input,
            &tx,
        ),
        ProviderKind::Anthropic => run_anthropic_loop(
            &client,
            &config,
            permissions,
            &workspace,
            &system_prompt,
            &history,
            &user_input,
            &tx,
        ),
        ProviderKind::Gemini => run_gemini_loop(
            &client,
            &config,
            permissions,
            &workspace,
            &system_prompt,
            &history,
            &user_input,
            &tx,
        ),
    };

    let _ = tx.send(AgentEvent::Finished(res));
}

fn run_tool_with_permission(
    permissions: PermissionMode,
    workspace: &str,
    tool_name: &str,
    args: &Value,
    tx: &Sender<AgentEvent>,
) -> String {
    if permissions.requires_approval(tool_name) {
        let args_pretty =
            serde_json::to_string_pretty(args).unwrap_or_else(|_| args.to_string());
        let (reply_tx, reply_rx) = mpsc::channel();
        let _ = tx.send(AgentEvent::Status(format!(
            "Esperando aprobación para {tool_name}..."
        )));
        let _ = tx.send(AgentEvent::ApprovalRequired(ApprovalRequest {
            tool_name: tool_name.to_string(),
            arguments: args_pretty,
            reply_tx,
        }));
        let approved = reply_rx.recv().unwrap_or(false);
        if !approved {
            return format!("Permiso denegado por el usuario para ejecutar '{tool_name}'.");
        }
    }

    let _ = tx.send(AgentEvent::Status(format!("Ejecutando {tool_name}...")));
    let exec = execute_tool(workspace, tool_name, args);
    let out = exec.record.output.clone();
    let _ = tx.send(AgentEvent::ToolExecuted(exec.record));
    if let Some(art) = exec.artifact {
        let _ = tx.send(AgentEvent::ArtifactCreated(art));
    }
    if let Some(steps) = exec.steps {
        let _ = tx.send(AgentEvent::StepUpdate(steps));
    }
    out
}

fn try_local_slash_command(
    permissions: PermissionMode,
    workspace: &str,
    input: &str,
    tx: &Sender<AgentEvent>,
) -> Option<Result<(), String>> {
    let trimmed = input.trim();
    let (tool, args) = if let Some(rest) = trimmed.strip_prefix("/ls") {
        let p = rest.trim();
        ("list_dir", json!({ "path": if p.is_empty() { "." } else { p } }))
    } else if let Some(rest) = trimmed.strip_prefix("/read ") {
        ("read_file", json!({ "path": rest.trim() }))
    } else if let Some(rest) = trimmed.strip_prefix("/search ") {
        ("search_text", json!({ "query": rest.trim(), "path": "." }))
    } else if let Some(rest) = trimmed.strip_prefix("/run ") {
        ("run_command", json!({ "command": rest.trim() }))
    } else {
        return None;
    };

    let output = run_tool_with_permission(permissions, workspace, tool, &args, tx);
    let summary = format!("```text\n{output}\n```");
    let _ = tx.send(AgentEvent::MessageAdded(ChatMessage::tool(tool, summary)));
    Some(Ok(()))
}

fn compute_metrics(
    model: &str,
    elapsed_secs: f32,
    prompt_tokens: u64,
    cached_tokens: u64,
    output_tokens: u64,
) -> UsageMetrics {
    let window = model_context_window(model).max(1);
    let total_tokens = prompt_tokens + output_tokens;
    let tps = if elapsed_secs > 0.01 && output_tokens > 0 {
        output_tokens as f32 / elapsed_secs
    } else {
        0.0
    };
    let cache_pct = if prompt_tokens > 0 {
        ((cached_tokens as f32 / prompt_tokens as f32) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let ctx_pct = ((total_tokens as f32 / window as f32) * 100.0).clamp(0.0, 100.0);

    UsageMetrics {
        tokens_per_sec: tps,
        cache_hit_pct: cache_pct,
        context_pct: ctx_pct,
        prompt_tokens,
        cached_tokens,
        output_tokens,
        context_window: window,
    }
}

fn run_openai_loop(
    client: &Client,
    config: &ProviderConfig,
    permissions: PermissionMode,
    workspace: &str,
    system_prompt: &str,
    history: &[ChatMessage],
    user_input: &str,
    tx: &Sender<AgentEvent>,
) -> Result<(), String> {
    let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let mut messages = vec![json!({ "role": "system", "content": system_prompt })];

    for m in history {
        match m.role {
            Role::User => messages.push(json!({ "role": "user", "content": m.content })),
            Role::Assistant => messages.push(json!({ "role": "assistant", "content": m.content })),
            _ => {}
        }
    }
    messages.push(json!({ "role": "user", "content": user_input }));

    let tools = openai_tool_schemas();

    for round in 0..config.max_tool_rounds.max(1) {
        let _ = tx.send(AgentEvent::Status(format!(
            "Consultando {} (paso {})...",
            config.model,
            round + 1
        )));

        let body = json!({
            "model": config.model,
            "temperature": config.temperature,
            "messages": messages,
            "tools": tools,
            "tool_choice": "auto"
        });

        let mut req = client.post(&url).json(&body);
        if !config.api_key.trim().is_empty() {
            req = req.bearer_auth(config.api_key.trim());
        }

        let start = Instant::now();
        let resp = req.send().map_err(|e| format!("Network error: {e}"))?;
        let status = resp.status();
        let val: Value = resp
            .json()
            .map_err(|e| format!("Invalid JSON response ({status}): {e}"))?;
        let elapsed = start.elapsed().as_secs_f32();

        if !status.is_success() {
            return Err(format!("API error ({status}): {val}"));
        }

        let prompt_toks = val.pointer("/usage/prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let cached_toks = val
            .pointer("/usage/prompt_tokens_details/cached_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let out_toks = val
            .pointer("/usage/completion_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);

        let msg = val
            .pointer("/choices/0/message")
            .ok_or_else(|| format!("Unexpected response shape: {val}"))?
            .clone();

        let mut text_chars = 0usize;
        if let Some(content) = msg.get("content").and_then(|c| c.as_str()) {
            if !content.trim().is_empty() {
                text_chars = content.len();
                let _ = tx.send(AgentEvent::MessageAdded(ChatMessage::new(
                    Role::Assistant,
                    content,
                )));
            }
        }

        let effective_out = if out_toks > 0 { out_toks } else { (text_chars / 4) as u64 };
        let effective_prompt = if prompt_toks > 0 {
            prompt_toks
        } else {
            ((system_prompt.len() + user_input.len()) / 4) as u64
        };
        let _ = tx.send(AgentEvent::MetricsUpdate(compute_metrics(
            &config.model,
            elapsed,
            effective_prompt,
            cached_toks,
            effective_out,
        )));

        let tool_calls = msg
            .get("tool_calls")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        messages.push(msg);

        if tool_calls.is_empty() {
            return Ok(());
        }

        for tc in tool_calls {
            let call_id = tc.get("id").and_then(|v| v.as_str()).unwrap_or("call_0");
            let fn_name = tc
                .pointer("/function/name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let args_raw = tc
                .pointer("/function/arguments")
                .and_then(|v| v.as_str())
                .unwrap_or("{}");
            let args_val: Value = serde_json::from_str(args_raw).unwrap_or_else(|_| json!({}));

            let tool_out = run_tool_with_permission(permissions, workspace, fn_name, &args_val, tx);

            messages.push(json!({
                "role": "tool",
                "tool_call_id": call_id,
                "content": tool_out
            }));
        }
    }

    Err("Se alcanzó el límite máximo de iteraciones de herramientas.".to_string())
}

fn run_anthropic_loop(
    client: &Client,
    config: &ProviderConfig,
    permissions: PermissionMode,
    workspace: &str,
    system_prompt: &str,
    history: &[ChatMessage],
    user_input: &str,
    tx: &Sender<AgentEvent>,
) -> Result<(), String> {
    let url = format!("{}/messages", config.base_url.trim_end_matches('/'));
    let mut messages = Vec::new();
    for m in history {
        match m.role {
            Role::User => messages.push(json!({ "role": "user", "content": m.content })),
            Role::Assistant => messages.push(json!({ "role": "assistant", "content": m.content })),
            _ => {}
        }
    }
    messages.push(json!({ "role": "user", "content": user_input }));

    let tools = anthropic_tool_schemas();

    for round in 0..config.max_tool_rounds.max(1) {
        let _ = tx.send(AgentEvent::Status(format!(
            "Consultando Claude ({}, paso {})...",
            config.model,
            round + 1
        )));

        let body = json!({
            "model": config.model,
            "max_tokens": 4096,
            "temperature": config.temperature,
            "system": system_prompt,
            "messages": messages,
            "tools": tools
        });

        let start = Instant::now();
        let resp = client
            .post(&url)
            .header("x-api-key", config.api_key.trim())
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send()
            .map_err(|e| format!("Network error: {e}"))?;

        let status = resp.status();
        let val: Value = resp
            .json()
            .map_err(|e| format!("Invalid JSON response ({status}): {e}"))?;
        let elapsed = start.elapsed().as_secs_f32();

        if !status.is_success() {
            return Err(format!("Anthropic API error ({status}): {val}"));
        }

        let prompt_toks = val.pointer("/usage/input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let cached_toks = val
            .pointer("/usage/cache_read_input_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let out_toks = val.pointer("/usage/output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let _ = tx.send(AgentEvent::MetricsUpdate(compute_metrics(
            &config.model,
            elapsed,
            prompt_toks,
            cached_toks,
            out_toks,
        )));

        let content_blocks = val
            .get("content")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut tool_results = Vec::new();
        for block in &content_blocks {
            match block.get("type").and_then(|t| t.as_str()).unwrap_or("") {
                "text" => {
                    if let Some(txt) = block.get("text").and_then(|t| t.as_str()) {
                        if !txt.trim().is_empty() {
                            let _ = tx.send(AgentEvent::MessageAdded(ChatMessage::new(
                                Role::Assistant,
                                txt,
                            )));
                        }
                    }
                }
                "tool_use" => {
                    let id = block.get("id").and_then(|v| v.as_str()).unwrap_or("tu_0");
                    let name = block.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    let input = block.get("input").cloned().unwrap_or_else(|| json!({}));

                    let tool_out =
                        run_tool_with_permission(permissions, workspace, name, &input, tx);

                    tool_results.push(json!({
                        "type": "tool_result",
                        "tool_use_id": id,
                        "content": tool_out
                    }));
                }
                _ => {}
            }
        }

        messages.push(json!({ "role": "assistant", "content": content_blocks }));
        if tool_results.is_empty() {
            return Ok(());
        }
        messages.push(json!({ "role": "user", "content": tool_results }));
    }

    Err("Se alcanzó el límite máximo de iteraciones de herramientas.".to_string())
}

fn run_gemini_loop(
    client: &Client,
    config: &ProviderConfig,
    permissions: PermissionMode,
    workspace: &str,
    system_prompt: &str,
    history: &[ChatMessage],
    user_input: &str,
    tx: &Sender<AgentEvent>,
) -> Result<(), String> {
    let url = format!(
        "{}/models/{}:generateContent?key={}",
        config.base_url.trim_end_matches('/'),
        config.model,
        config.api_key.trim()
    );

    let mut contents = Vec::new();
    for m in history {
        match m.role {
            Role::User => contents.push(json!({
                "role": "user",
                "parts": [{ "text": m.content }]
            })),
            Role::Assistant => contents.push(json!({
                "role": "model",
                "parts": [{ "text": m.content }]
            })),
            _ => {}
        }
    }
    contents.push(json!({
        "role": "user",
        "parts": [{ "text": user_input }]
    }));

    let tools = gemini_tool_schemas();

    for round in 0..config.max_tool_rounds.max(1) {
        let _ = tx.send(AgentEvent::Status(format!(
            "Consultando Gemini ({}, paso {})...",
            config.model,
            round + 1
        )));

        let supports_thinking = config.model.starts_with("gemini-4")
            || config.model == "gemini-helium"
            || config.model.contains("flash-lite");

        let generation_config = if supports_thinking {
            json!({
                "temperature": config.temperature,
                "thinkingConfig": {
                    "thinkingLevel": config.thinking_level.api_value()
                }
            })
        } else {
            json!({ "temperature": config.temperature })
        };

        let body = json!({
            "systemInstruction": { "parts": [{ "text": system_prompt }] },
            "contents": contents,
            "tools": tools,
            "generationConfig": generation_config
        });

        let start = Instant::now();
        let resp = client
            .post(&url)
            .json(&body)
            .send()
            .map_err(|e| format!("Network error: {e}"))?;

        let status = resp.status();
        let val: Value = resp
            .json()
            .map_err(|e| format!("Invalid JSON response ({status}): {e}"))?;
        let elapsed = start.elapsed().as_secs_f32();

        if !status.is_success() {
            return Err(format!("Gemini API error ({status}): {val}"));
        }

        let prompt_toks = val
            .pointer("/usageMetadata/promptTokenCount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let cached_toks = val
            .pointer("/usageMetadata/cachedContentTokenCount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let candidates_toks = val
            .pointer("/usageMetadata/candidatesTokenCount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let thoughts_toks = val
            .pointer("/usageMetadata/thoughtsTokenCount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let total_out_toks = candidates_toks + thoughts_toks;

        let parts = val
            .pointer("/candidates/0/content/parts")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut text_chars = 0usize;
        let mut fn_responses = Vec::new();
        for part in &parts {
            if let Some(txt) = part.get("text").and_then(|t| t.as_str()) {
                if !txt.trim().is_empty() {
                    text_chars += txt.len();
                    let _ = tx.send(AgentEvent::MessageAdded(ChatMessage::new(
                        Role::Assistant,
                        txt,
                    )));
                }
            }
            if let Some(fc) = part.get("functionCall") {
                let name = fc.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = fc.get("args").cloned().unwrap_or_else(|| json!({}));

                let tool_out =
                    run_tool_with_permission(permissions, workspace, name, &args, tx);

                fn_responses.push(json!({
                    "functionResponse": {
                        "name": name,
                        "response": { "result": tool_out }
                    }
                }));
            }
        }

        let effective_out = if total_out_toks > 0 {
            total_out_toks
        } else {
            (text_chars / 4) as u64
        };
        let _ = tx.send(AgentEvent::MetricsUpdate(compute_metrics(
            &config.model,
            elapsed,
            prompt_toks,
            cached_toks,
            effective_out,
        )));

        contents.push(json!({ "role": "model", "parts": parts }));
        if fn_responses.is_empty() {
            return Ok(());
        }
        contents.push(json!({ "role": "user", "parts": fn_responses }));
    }

    Err("Se alcanzó el límite máximo de iteraciones de herramientas.".to_string())
}

pub fn fetch_available_models(config: &ProviderConfig) -> Result<Vec<String>, String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    match config.kind {
        ProviderKind::Gemini => {
            if config.api_key.trim().is_empty() {
                return Err("Falta API key de Gemini".to_string());
            }
            let url = format!(
                "{}/models?key={}",
                config.base_url.trim_end_matches('/'),
                config.api_key.trim()
            );
            let resp = client.get(&url).send().map_err(|e| format!("Network error: {e}"))?;
            let status = resp.status();
            let val: Value = resp
                .json()
                .map_err(|e| format!("Invalid JSON ({status}): {e}"))?;
            if !status.is_success() {
                return Err(format!("API error ({status})"));
            }
            let mut models = Vec::new();
            if let Some(arr) = val.get("models").and_then(|v| v.as_array()) {
                for m in arr {
                    if let Some(name) = m.get("name").and_then(|v| v.as_str()) {
                        let clean = name.strip_prefix("models/").unwrap_or(name);
                        if clean.starts_with("gemini") {
                            models.push(clean.to_string());
                        }
                    }
                }
            }
            models.sort();
            models.dedup();
            Ok(models)
        }
        ProviderKind::OpenAiCompatible | ProviderKind::Ollama => {
            let url = format!("{}/models", config.base_url.trim_end_matches('/'));
            let mut req = client.get(&url);
            if !config.api_key.trim().is_empty() {
                req = req.bearer_auth(config.api_key.trim());
            }
            let resp = req.send().map_err(|e| format!("Network error: {e}"))?;
            let status = resp.status();
            let val: Value = resp
                .json()
                .map_err(|e| format!("Invalid JSON ({status}): {e}"))?;
            if !status.is_success() {
                return Err(format!("API error ({status})"));
            }
            let mut models = Vec::new();
            if let Some(arr) = val.get("data").and_then(|v| v.as_array()) {
                for m in arr {
                    if let Some(id) = m.get("id").and_then(|v| v.as_str()) {
                        models.push(id.to_string());
                    }
                }
            }
            models.sort();
            models.dedup();
            Ok(models)
        }
        ProviderKind::Anthropic => Ok(config
            .kind
            .suggested_models()
            .iter()
            .map(|s| s.to_string())
            .collect()),
    }
}
