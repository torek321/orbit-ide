use std::io::{BufRead, BufReader};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use reqwest::blocking::Client;
use serde_json::{json, Value};

use crate::agent::agent_loop::{dispatch_tool_safely, local_slash_args, AgentTurnParams};
use crate::tools::{
    anthropic_tool_schemas, gemini_tool_schemas, openai_tool_schemas, ToolContext,
};
use crate::types::{
    model_context_window, resolve_api_model, AgentEvent, Attachment, ChatMessage, ProviderConfig,
    ProviderKind, Role, UsageMetrics,
};

fn shared_http_client() -> Result<&'static Client, String> {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    if let Some(c) = CLIENT.get() {
        return Ok(c);
    }
    let built = Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(180))
        .pool_idle_timeout(Duration::from_secs(90))
        .pool_max_idle_per_host(8)
        .tcp_nodelay(true)
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;
    let _ = CLIENT.set(built);
    Ok(CLIENT.get().expect("client initialized"))
}

pub fn run_provider_turn(params: AgentTurnParams) {
    let tx = params.tx.clone();
    let tool_ctx = ToolContext {
        session_id: &params.session_id,
        workspace: &params.workspace,
        config: &params.config,
        security: &params.security,
        tasks: &params.tasks,
        subagents: &params.subagents,
        mcp_cfg: &params.mcp_cfg,
        mcp_tools: &params.mcp_tools,
        tx: &params.tx,
    };

    // Built-in local slash commands work even without an API key
    if let Some((tool, args)) = local_slash_args(params.user_input.trim()) {
        let output = dispatch_tool_safely(&tool_ctx, &params.hooks, tool, &args);
        let summary = format!("```text\n{output}\n```");
        let _ = tx.send(AgentEvent::MessageAdded(ChatMessage::tool(tool, summary)));
        let _ = tx.send(AgentEvent::Finished(Ok(())));
        return;
    }

    if params.config.kind != ProviderKind::Ollama && params.config.api_key.trim().is_empty() {
        let msg = format!(
            "No hay API key configurada para **{}**.\n\n\
             Puedes:\n\
             1. Abrir **Ajustes** y pegar tu API key (o cambiar a **Ollama Local**).\n\
             2. O probar las herramientas locales con comandos rápidos: `/ls .`, `/read Cargo.toml`, `/search fn main`, `/run cargo --version`.",
            params.config.kind.label()
        );
        let _ = tx.send(AgentEvent::MessageAdded(ChatMessage::new(Role::Assistant, msg)));
        let _ = tx.send(AgentEvent::Finished(Ok(())));
        return;
    }

    let client = match shared_http_client() {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(AgentEvent::Finished(Err(e)));
            return;
        }
    };

    let res = match params.config.kind {
        ProviderKind::OpenAiCompatible | ProviderKind::Ollama => {
            run_openai_loop(&client, &params, &tool_ctx)
        }
        ProviderKind::Anthropic => run_anthropic_loop(&client, &params, &tool_ctx),
        ProviderKind::Gemini => run_gemini_loop(&client, &params, &tool_ctx),
    };

    let _ = tx.send(AgentEvent::Finished(res));
}

pub fn single_shot_text(
    config: &ProviderConfig,
    system_prompt: &str,
    prompt: &str,
) -> Result<String, String> {
    if config.kind != ProviderKind::Ollama && config.api_key.trim().is_empty() {
        return Err("Falta API key para ejecutar el subagente/tarea.".to_string());
    }
    let client = shared_http_client()?;
    let (api_model, _) = resolve_api_model(&config.model);

    match config.kind {
        ProviderKind::Gemini => {
            let url = format!(
                "{}/models/{}:generateContent?key={}",
                config.base_url.trim_end_matches('/'),
                api_model,
                config.api_key.trim()
            );
            let body = json!({
                "systemInstruction": { "parts": [{ "text": system_prompt }] },
                "contents": [{ "role": "user", "parts": [{ "text": prompt }] }],
                "generationConfig": { "temperature": config.temperature }
            });
            let resp = client.post(&url).json(&body).send().map_err(|e| e.to_string())?;
            let status = resp.status();
            let val: Value = resp.json().map_err(|e| e.to_string())?;
            if !status.is_success() {
                return Err(format!("Gemini {status}: {val}"));
            }
            let text = val
                .pointer("/candidates/0/content/parts")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            Ok(text)
        }
        ProviderKind::OpenAiCompatible | ProviderKind::Ollama => {
            let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
            let body = json!({
                "model": api_model,
                "temperature": config.temperature,
                "messages": [
                    { "role": "system", "content": system_prompt },
                    { "role": "user", "content": prompt }
                ]
            });
            let mut req = client.post(&url).json(&body);
            if !config.api_key.trim().is_empty() {
                req = req.bearer_auth(config.api_key.trim());
            }
            let resp = req.send().map_err(|e| e.to_string())?;
            let status = resp.status();
            let val: Value = resp.json().map_err(|e| e.to_string())?;
            if !status.is_success() {
                return Err(format!("API {status}: {val}"));
            }
            Ok(val
                .pointer("/choices/0/message/content")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string())
        }
        ProviderKind::Anthropic => {
            let url = format!("{}/messages", config.base_url.trim_end_matches('/'));
            let body = json!({
                "model": api_model,
                "max_tokens": 2048,
                "temperature": config.temperature,
                "system": system_prompt,
                "messages": [{ "role": "user", "content": prompt }]
            });
            let resp = client
                .post(&url)
                .header("x-api-key", config.api_key.trim())
                .header("anthropic-version", "2023-06-01")
                .json(&body)
                .send()
                .map_err(|e| e.to_string())?;
            let status = resp.status();
            let val: Value = resp.json().map_err(|e| e.to_string())?;
            if !status.is_success() {
                return Err(format!("Anthropic {status}: {val}"));
            }
            Ok(val
                .get("content")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default())
        }
    }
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
    params: &AgentTurnParams,
    tool_ctx: &ToolContext<'_>,
) -> Result<(), String> {
    let url = format!("{}/chat/completions", params.config.base_url.trim_end_matches('/'));
    let (api_model, _) = resolve_api_model(&params.config.model);
    let mut messages = vec![json!({ "role": "system", "content": params.system_prompt })];

    for m in &params.history {
        match m.role {
            Role::User => messages.push(json!({ "role": "user", "content": m.content })),
            Role::Assistant => messages.push(json!({ "role": "assistant", "content": m.content })),
            _ => {}
        }
    }
    messages.push(json!({
        "role": "user",
        "content": build_openai_user_content(&params.user_input, &params.attachments)
    }));

    let tools = openai_tool_schemas(&params.mcp_tools);

    for round in 0..params.config.max_tool_rounds.max(1) {
        let _ = params.tx.send(AgentEvent::Status(format!(
            "Consultando {api_model} (paso {})...",
            round + 1
        )));

        let body = json!({
            "model": api_model,
            "temperature": params.config.temperature,
            "messages": messages,
            "tools": tools,
            "tool_choice": "auto"
        });

        let mut req = client.post(&url).json(&body);
        if !params.config.api_key.trim().is_empty() {
            req = req.bearer_auth(params.config.api_key.trim());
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
                let _ = params
                    .tx
                    .send(AgentEvent::MessageAdded(ChatMessage::new(Role::Assistant, content)));
            }
        }

        let eff_out = if out_toks > 0 { out_toks } else { (text_chars / 4) as u64 };
        let eff_prompt = if prompt_toks > 0 {
            prompt_toks
        } else {
            ((params.system_prompt.len() + params.user_input.len()) / 4) as u64
        };
        let _ = params.tx.send(AgentEvent::MetricsUpdate(compute_metrics(
            &params.config.model,
            elapsed,
            eff_prompt,
            cached_toks,
            eff_out,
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

            let tool_out = dispatch_tool_safely(tool_ctx, &params.hooks, fn_name, &args_val);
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
    params: &AgentTurnParams,
    tool_ctx: &ToolContext<'_>,
) -> Result<(), String> {
    let url = format!("{}/messages", params.config.base_url.trim_end_matches('/'));
    let (api_model, _) = resolve_api_model(&params.config.model);
    let mut messages = Vec::new();
    for m in &params.history {
        match m.role {
            Role::User => messages.push(json!({ "role": "user", "content": m.content })),
            Role::Assistant => messages.push(json!({ "role": "assistant", "content": m.content })),
            _ => {}
        }
    }
    messages.push(json!({
        "role": "user",
        "content": build_anthropic_user_content(&params.user_input, &params.attachments)
    }));

    let tools = anthropic_tool_schemas(&params.mcp_tools);

    for round in 0..params.config.max_tool_rounds.max(1) {
        let _ = params.tx.send(AgentEvent::Status(format!(
            "Consultando Claude ({api_model}, paso {})...",
            round + 1
        )));

        let body = json!({
            "model": api_model,
            "max_tokens": 4096,
            "temperature": params.config.temperature,
            "system": [{
                "type": "text",
                "text": params.system_prompt,
                "cache_control": { "type": "ephemeral" }
            }],
            "messages": messages,
            "tools": tools
        });

        let start = Instant::now();
        let resp = client
            .post(&url)
            .header("x-api-key", params.config.api_key.trim())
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
        let _ = params.tx.send(AgentEvent::MetricsUpdate(compute_metrics(
            &params.config.model,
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
                            let _ = params
                                .tx
                                .send(AgentEvent::MessageAdded(ChatMessage::new(Role::Assistant, txt)));
                        }
                    }
                }
                "tool_use" => {
                    let id = block.get("id").and_then(|v| v.as_str()).unwrap_or("tu_0");
                    let name = block.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    let input = block.get("input").cloned().unwrap_or_else(|| json!({}));

                    let tool_out = dispatch_tool_safely(tool_ctx, &params.hooks, name, &input);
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
    params: &AgentTurnParams,
    tool_ctx: &ToolContext<'_>,
) -> Result<(), String> {
    let (primary_model, executor_model) = resolve_api_model(&params.config.model);
    let mut contents = Vec::new();
    for m in &params.history {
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
        "parts": build_gemini_user_parts(&params.user_input, &params.attachments)
    }));

    let tools = gemini_tool_schemas(&params.mcp_tools);

    for round in 0..params.config.max_tool_rounds.max(1) {
        // Orchestrator uses planner model on round 0 and fast executor on follow-up tool rounds
        let active_model = if round == 0 {
            primary_model
        } else {
            executor_model.unwrap_or(primary_model)
        };

        let _ = params.tx.send(AgentEvent::Status(format!(
            "Consultando {active_model} (paso {})...",
            round + 1
        )));

        let supports_thinking = active_model.starts_with("gemini-4")
            || active_model == "gemini-helium"
            || active_model.contains("flash-lite");

        let generation_config = if supports_thinking {
            json!({
                "temperature": params.config.temperature,
                "thinkingConfig": {
                    "thinkingLevel": params.config.thinking_level.api_value()
                }
            })
        } else {
            json!({ "temperature": params.config.temperature })
        };

        let body = json!({
            "systemInstruction": { "parts": [{ "text": params.system_prompt }] },
            "contents": contents,
            "tools": tools,
            "generationConfig": generation_config
        });

        let start = Instant::now();
        let (parts, prompt_toks, cached_toks, total_out_toks, gen_elapsed) = if params.config.streaming {
            let stream_url = format!(
                "{}/models/{}:streamGenerateContent?alt=sse&key={}",
                params.config.base_url.trim_end_matches('/'),
                active_model,
                params.config.api_key.trim()
            );
            gemini_stream_request(client, &stream_url, &body, &params.tx, &params.config.model)?
        } else {
            let url = format!(
                "{}/models/{}:generateContent?key={}",
                params.config.base_url.trim_end_matches('/'),
                active_model,
                params.config.api_key.trim()
            );
            let resp = client
                .post(&url)
                .json(&body)
                .send()
                .map_err(|e| format!("Network error: {e}"))?;
            let status = resp.status();
            let val: Value = resp
                .json()
                .map_err(|e| format!("Invalid JSON response ({status}): {e}"))?;
            if !status.is_success() {
                return Err(format!("Gemini API error ({status}): {val}"));
            }
            let p_parts = val
                .pointer("/candidates/0/content/parts")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let pt = val.pointer("/usageMetadata/promptTokenCount").and_then(|v| v.as_u64()).unwrap_or(0);
            let ct = val.pointer("/usageMetadata/cachedContentTokenCount").and_then(|v| v.as_u64()).unwrap_or(0);
            let ot = val.pointer("/usageMetadata/candidatesTokenCount").and_then(|v| v.as_u64()).unwrap_or(0)
                + val.pointer("/usageMetadata/thoughtsTokenCount").and_then(|v| v.as_u64()).unwrap_or(0);
            for part in &p_parts {
                if let Some(txt) = part.get("text").and_then(|t| t.as_str()) {
                    if !txt.trim().is_empty() {
                        let _ = params
                            .tx
                            .send(AgentEvent::MessageAdded(ChatMessage::new(Role::Assistant, txt)));
                    }
                }
            }
            (p_parts, pt, ct, ot, start.elapsed().as_secs_f32())
        };
        let elapsed = gen_elapsed;

        let mut text_chars = 0usize;
        let mut fn_responses = Vec::new();
        for part in &parts {
            if let Some(txt) = part.get("text").and_then(|t| t.as_str()) {
                text_chars += txt.len();
            }
            if let Some(fc) = part.get("functionCall") {
                let name = fc.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = fc.get("args").cloned().unwrap_or_else(|| json!({}));

                let tool_out = dispatch_tool_safely(tool_ctx, &params.hooks, name, &args);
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
        let _ = params.tx.send(AgentEvent::MetricsUpdate(compute_metrics(
            &params.config.model,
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

fn gemini_stream_request(
    client: &Client,
    url: &str,
    body: &Value,
    tx: &std::sync::mpsc::Sender<AgentEvent>,
    model_id: &str,
) -> Result<(Vec<Value>, u64, u64, u64, f32), String> {
    let resp = client
        .post(url)
        .json(body)
        .send()
        .map_err(|e| format!("Network error: {e}"))?;
    let status = resp.status();
    if !status.is_success() {
        let err_body = resp.text().unwrap_or_default();
        return Err(format!("Gemini API error ({status}): {err_body}"));
    }

    let req_started = Instant::now();
    let mut first_chunk_at: Option<Instant> = None;
    let mut started = false;
    let mut reported_ttfb = false;
    let mut all_parts = Vec::new();
    let mut prompt_toks = 0u64;
    let mut cached_toks = 0u64;
    let mut out_toks = 0u64;
    let mut streamed_chars = 0usize;
    let mut last_metric_emit = Instant::now();

    let reader = BufReader::with_capacity(2048, resp);
    for line in reader.lines().map_while(Result::ok) {
        let Some(data) = line.strip_prefix("data:") else {
            continue;
        };
        let payload = data.trim();
        if payload.is_empty() || payload == "[DONE]" {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(payload) else {
            continue;
        };

        let now = Instant::now();
        if first_chunk_at.is_none() {
            first_chunk_at = Some(now);
        }
        if !reported_ttfb {
            reported_ttfb = true;
            let _ = tx.send(AgentEvent::Status(format!(
                "Recibiendo respuesta (API {}ms)...",
                req_started.elapsed().as_millis()
            )));
        }

        if let Some(u) = val.get("usageMetadata") {
            prompt_toks = u.get("promptTokenCount").and_then(|v| v.as_u64()).unwrap_or(prompt_toks);
            cached_toks = u
                .get("cachedContentTokenCount")
                .and_then(|v| v.as_u64())
                .unwrap_or(cached_toks);
            let ct = u.get("candidatesTokenCount").and_then(|v| v.as_u64()).unwrap_or(0);
            let tt = u.get("thoughtsTokenCount").and_then(|v| v.as_u64()).unwrap_or(0);
            if ct + tt > 0 {
                out_toks = ct + tt;
            }
        }

        if let Some(parts) = val
            .pointer("/candidates/0/content/parts")
            .and_then(|v| v.as_array())
        {
            for part in parts {
                let is_thought = part.get("thought").and_then(|v| v.as_bool()).unwrap_or(false);
                if !is_thought {
                    if let Some(txt) = part.get("text").and_then(|t| t.as_str()) {
                        if !txt.is_empty() {
                            if !started {
                                started = true;
                                let _ = tx.send(AgentEvent::StreamStart);
                            }
                            streamed_chars += txt.len();
                            let _ = tx.send(AgentEvent::StreamDelta(txt.to_string()));
                        }
                    }
                }
                all_parts.push(part.clone());
            }
        }

        // Emit live tok/s updates smoothly without flooding the UI channel
        if last_metric_emit.elapsed() >= Duration::from_millis(120) {
            last_metric_emit = now;
            let gen_secs = first_chunk_at
                .map(|fc| fc.elapsed().as_secs_f32())
                .unwrap_or_else(|| req_started.elapsed().as_secs_f32());
            let est_out = if out_toks > 0 {
                out_toks
            } else {
                ((streamed_chars as f32) / 4.0).ceil() as u64
            };
            if est_out > 0 && gen_secs > 0.02 {
                let _ = tx.send(AgentEvent::MetricsUpdate(compute_metrics(
                    model_id,
                    gen_secs,
                    prompt_toks,
                    cached_toks,
                    est_out,
                )));
            }
        }
    }

    if started {
        let _ = tx.send(AgentEvent::StreamEnd);
    }

    let gen_secs = first_chunk_at
        .map(|fc| fc.elapsed().as_secs_f32())
        .filter(|&s| s >= 0.05)
        .unwrap_or_else(|| req_started.elapsed().as_secs_f32());

    Ok((all_parts, prompt_toks, cached_toks, out_toks, gen_secs))
}

fn build_gemini_user_parts(text: &str, attachments: &[Attachment]) -> Vec<Value> {
    let mut parts = vec![json!({ "text": text })];
    for a in attachments {
        if a.is_image && !a.data_base64.is_empty() {
            parts.push(json!({
                "inlineData": {
                    "mimeType": a.mime_type,
                    "data": a.data_base64
                }
            }));
        } else if !a.data_base64.is_empty() && a.size_bytes <= 128_000 {
            if let Ok(bytes) = base64::Engine::decode(
                &base64::engine::general_purpose::STANDARD,
                &a.data_base64,
            ) {
                if let Ok(txt) = String::from_utf8(bytes) {
                    parts.push(json!({
                        "text": format!("\n[Adjunto: {}]\n```\n{txt}\n```", a.name)
                    }));
                }
            }
        }
    }
    parts
}

fn build_openai_user_content(text: &str, attachments: &[Attachment]) -> Value {
    if attachments.is_empty() {
        return Value::String(text.to_string());
    }
    let mut parts = vec![json!({ "type": "text", "text": text })];
    for a in attachments {
        if a.is_image && !a.data_base64.is_empty() {
            parts.push(json!({
                "type": "image_url",
                "image_url": { "url": format!("data:{};base64,{}", a.mime_type, a.data_base64) }
            }));
        }
    }
    Value::Array(parts)
}

fn build_anthropic_user_content(text: &str, attachments: &[Attachment]) -> Value {
    if attachments.is_empty() {
        return Value::String(text.to_string());
    }
    let mut blocks = vec![json!({ "type": "text", "text": text })];
    for a in attachments {
        if a.is_image && !a.data_base64.is_empty() {
            blocks.push(json!({
                "type": "image",
                "source": {
                    "type": "base64",
                    "media_type": a.mime_type,
                    "data": a.data_base64
                }
            }));
        }
    }
    Value::Array(blocks)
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
