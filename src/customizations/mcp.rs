use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::store::orbit_home_dir;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct McpServerConfig {
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
    #[serde(default, alias = "serverUrl")]
    pub url: Option<String>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
}

impl McpServerConfig {
    pub fn is_http(&self) -> bool {
        self.url.as_deref().map(|u| !u.trim().is_empty()).unwrap_or(false)
    }

    pub fn transport_label(&self) -> &'static str {
        if self.is_http() {
            "HTTP"
        } else {
            "stdio"
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct McpConfigFile {
    #[serde(rename = "mcpServers", default)]
    pub mcp_servers: HashMap<String, McpServerConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolInfo {
    pub server: String,
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpResourceInfo {
    pub server: String,
    pub uri: String,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct McpServerStatus {
    pub name: String,
    pub transport: String,
    pub connected: bool,
    pub error: Option<String>,
    pub tools: Vec<McpToolInfo>,
    pub resources: Vec<McpResourceInfo>,
}

pub fn mcp_config_path() -> PathBuf {
    orbit_home_dir().join("mcp_config.json")
}

pub fn load_mcp_config() -> (McpConfigFile, String) {
    let path = mcp_config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<McpConfigFile>(&raw) {
            return (cfg, raw);
        }
        return (McpConfigFile::default(), raw);
    }

    // Fallback discovery from ~/.gemini/config/mcp_config.json
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        let g = Path::new(&home).join(".gemini/config/mcp_config.json");
        if let Ok(raw) = fs::read_to_string(&g) {
            if let Ok(cfg) = serde_json::from_str::<McpConfigFile>(&raw) {
                return (cfg, raw);
            }
        }
    }

    let sample = "{\n  \"mcpServers\": {}\n}\n".to_string();
    (McpConfigFile::default(), sample)
}

pub fn save_mcp_config_raw(raw: &str) -> Result<McpConfigFile, String> {
    let parsed: McpConfigFile =
        serde_json::from_str(raw).map_err(|e| format!("JSON inválido: {e}"))?;
    let path = mcp_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create_dir_all: {e}"))?;
    }
    fs::write(&path, raw).map_err(|e| format!("write failed: {e}"))?;
    Ok(parsed)
}

pub fn save_mcp_config(cfg: &McpConfigFile) -> Result<String, String> {
    let raw = serde_json::to_string_pretty(cfg).map_err(|e| format!("JSON serialize: {e}"))?;
    save_mcp_config_raw(&raw)?;
    Ok(raw)
}

pub fn add_mcp_server(
    cfg: &mut McpConfigFile,
    name: String,
    server: McpServerConfig,
) -> Result<String, String> {
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        return Err("El nombre del servidor MCP no puede estar vacío.".to_string());
    }
    cfg.mcp_servers.insert(trimmed, server);
    save_mcp_config(cfg)
}

pub fn remove_mcp_server(cfg: &mut McpConfigFile, name: &str) -> Result<String, String> {
    cfg.mcp_servers.remove(name);
    save_mcp_config(cfg)
}

pub fn parse_json_or_sse_response(body: &str) -> Result<Value, String> {
    let trimmed = body.trim();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        return serde_json::from_str(trimmed).map_err(|e| format!("Invalid JSON: {e}"));
    }
    // Streamable HTTP SSE format: extract last `data: {...}` payload
    let mut last_json = None;
    for line in trimmed.lines() {
        if let Some(data) = line.strip_prefix("data:") {
            let payload = data.trim();
            if !payload.is_empty() && payload != "[DONE]" {
                if let Ok(val) = serde_json::from_str::<Value>(payload) {
                    last_json = Some(val);
                }
            }
        }
    }
    last_json.ok_or_else(|| format!("No JSON-RPC payload found in response: {trimmed}"))
}

pub fn discover_server(name: &str, cfg: &McpServerConfig) -> McpServerStatus {
    let mut status = McpServerStatus {
        name: name.to_string(),
        transport: cfg.transport_label().to_string(),
        ..Default::default()
    };

    let result = if cfg.is_http() {
        discover_http(name, cfg)
    } else {
        discover_stdio(name, cfg)
    };

    match result {
        Ok((tools, resources)) => {
            status.connected = true;
            status.tools = tools;
            status.resources = resources;
        }
        Err(e) => {
            status.connected = false;
            status.error = Some(e);
        }
    }
    status
}

pub fn call_mcp_tool(
    name: &str,
    cfg: &McpServerConfig,
    tool_name: &str,
    args: &Value,
) -> Result<String, String> {
    let req = json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": tool_name,
            "arguments": args
        }
    });

    let resp = if cfg.is_http() {
        call_http(cfg, &req)?
    } else {
        let mut child = spawn_stdio(cfg)?;
        let out = stdio_roundtrip(&mut child, &req, true)?;
        let _ = child.kill();
        out
    };

    if let Some(err) = resp.get("error") {
        return Err(format!("MCP '{name}' error: {err}"));
    }

    if let Some(content) = resp.pointer("/result/content").and_then(|v| v.as_array()) {
        let texts: Vec<&str> = content
            .iter()
            .filter_map(|c| c.get("text").and_then(|t| t.as_str()))
            .collect();
        if !texts.is_empty() {
            return Ok(texts.join("\n"));
        }
    }
    Ok(resp.get("result").cloned().unwrap_or(resp).to_string())
}

fn discover_http(
    name: &str,
    cfg: &McpServerConfig,
) -> Result<(Vec<McpToolInfo>, Vec<McpResourceInfo>), String> {
    let init = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "orbit-ide", "version": "0.2.13" }
        }
    });
    let (_, sid) = call_http_with_session(cfg, &init, None)?;
    let _ = call_http_with_session(
        cfg,
        &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        sid.as_deref(),
    );

    let (tools_resp, _) = call_http_with_session(
        cfg,
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }),
        sid.as_deref(),
    )?;
    let tools = extract_tools(name, &tools_resp);

    let resources = call_http_with_session(
        cfg,
        &json!({ "jsonrpc": "2.0", "id": 3, "method": "resources/list", "params": {} }),
        sid.as_deref(),
    )
    .map(|(v, _)| extract_resources(name, &v))
    .unwrap_or_default();

    Ok((tools, resources))
}

fn call_http_with_session(
    cfg: &McpServerConfig,
    payload: &Value,
    session_id: Option<&str>,
) -> Result<(Value, Option<String>), String> {
    let url = cfg.url.as_deref().ok_or("Missing MCP url")?;
    let client = Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let mut req = client
        .post(url)
        .header("Accept", "application/json, text/event-stream")
        .header("Content-Type", "application/json")
        .json(payload);
    if let Some(sid) = session_id {
        req = req.header("Mcp-Session-Id", sid);
    }
    for (k, v) in &cfg.headers {
        req = req.header(k, v);
    }

    let resp = req.send().map_err(|e| format!("MCP HTTP error: {e}"))?;
    let status = resp.status();
    let new_sid = resp
        .headers()
        .get("mcp-session-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .or_else(|| session_id.map(|s| s.to_string()));
    let text = resp.text().map_err(|e| format!("Read body error: {e}"))?;
    if !status.is_success() {
        return Err(format!("MCP HTTP {status}: {text}"));
    }
    if text.trim().is_empty() {
        return Ok((json!({ "result": {} }), new_sid));
    }
    Ok((parse_json_or_sse_response(&text)?, new_sid))
}

fn call_http(cfg: &McpServerConfig, payload: &Value) -> Result<Value, String> {
    let init = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "orbit-ide", "version": "0.2.13" }
        }
    });
    let (_, sid) = call_http_with_session(cfg, &init, None)?;
    let _ = call_http_with_session(
        cfg,
        &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        sid.as_deref(),
    );
    let (val, _) = call_http_with_session(cfg, payload, sid.as_deref())?;
    Ok(val)
}

fn spawn_stdio(cfg: &McpServerConfig) -> Result<Child, String> {
    let cmd = cfg.command.as_deref().ok_or("Missing MCP command")?;
    let mut c = {
        #[cfg(target_os = "windows")]
        {
            let lower = cmd.to_lowercase();
            if lower.ends_with(".exe") {
                let mut ch = Command::new(cmd);
                ch.args(&cfg.args);
                ch
            } else {
                let mut ch = Command::new("cmd");
                ch.arg("/C").arg(cmd).args(&cfg.args);
                ch
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let mut ch = Command::new(cmd);
            ch.args(&cfg.args);
            ch
        }
    };
    c.envs(&cfg.env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }

    c.spawn().map_err(|e| format!("Failed spawning '{cmd}': {e}"))
}

fn discover_stdio(
    name: &str,
    cfg: &McpServerConfig,
) -> Result<(Vec<McpToolInfo>, Vec<McpResourceInfo>), String> {
    let mut child = spawn_stdio(cfg)?;
    let tools_req = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} });
    let tools_resp = stdio_roundtrip(&mut child, &tools_req, true)?;
    let tools = extract_tools(name, &tools_resp);
    let _ = child.kill();
    Ok((tools, Vec::new()))
}

fn stdio_roundtrip(child: &mut Child, payload: &Value, send_init: bool) -> Result<Value, String> {
    let mut stdin = child.stdin.take().ok_or("Missing stdin")?;
    let stdout = child.stdout.take().ok_or("Missing stdout")?;
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();

    if send_init {
        let init = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "orbit-ide", "version": "0.2.13" }
            }
        });
        writeln!(stdin, "{init}").map_err(|e| format!("stdin init write: {e}"))?;
        stdin.flush().map_err(|e| format!("flush: {e}"))?;
        // Wait for the matching initialize response (id == 1) before sending initialized notification
        for _ in 0..32 {
            line.clear();
            let n = reader.read_line(&mut line).map_err(|e| format!("stdout init read: {e}"))?;
            if n == 0 {
                break;
            }
            let trimmed = line.trim();
            if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
                if val.get("id").and_then(|v| v.as_i64()) == Some(1) {
                    break;
                }
            }
        }
        let notif = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        writeln!(stdin, "{notif}").map_err(|e| format!("stdin notif write: {e}"))?;
        stdin.flush().map_err(|e| format!("flush: {e}"))?;
    }

    writeln!(stdin, "{payload}").map_err(|e| format!("stdin write: {e}"))?;
    stdin.flush().map_err(|e| format!("flush: {e}"))?;

    let target_id = payload.get("id");
    for _ in 0..64 {
        line.clear();
        let n = reader.read_line(&mut line).map_err(|e| format!("stdout read: {e}"))?;
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.starts_with('{') {
            if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
                if target_id.is_some() && val.get("id") == target_id {
                    return Ok(val);
                }
                if target_id.is_none() && (val.get("result").is_some() || val.get("error").is_some()) {
                    return Ok(val);
                }
            }
        }
    }
    Err("Sin respuesta JSON-RPC del servidor MCP".to_string())
}

fn extract_tools(server: &str, resp: &Value) -> Vec<McpToolInfo> {
    resp.pointer("/result/tools")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|t| {
                    let name = t.get("name")?.as_str()?.to_string();
                    let description = t
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let input_schema = t
                        .get("inputSchema")
                        .cloned()
                        .unwrap_or_else(|| json!({ "type": "object", "properties": {} }));
                    Some(McpToolInfo {
                        server: server.to_string(),
                        name,
                        description,
                        input_schema,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn extract_resources(server: &str, resp: &Value) -> Vec<McpResourceInfo> {
    resp.pointer("/result/resources")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|r| {
                    let uri = r.get("uri")?.as_str()?.to_string();
                    let name = r.get("name").and_then(|v| v.as_str()).unwrap_or(&uri).to_string();
                    Some(McpResourceInfo {
                        server: server.to_string(),
                        uri,
                        name,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_and_sse_mcp_payloads() {
        let plain = r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"ping","description":"Ping"}]}}"#;
        let v = parse_json_or_sse_response(plain).unwrap();
        let tools = extract_tools("demo", &v);
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "ping");

        let sse = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"tools\":[{\"name\":\"echo\"}]}}\n\n";
        let v2 = parse_json_or_sse_response(sse).unwrap();
        let tools2 = extract_tools("srv", &v2);
        assert_eq!(tools2[0].name, "echo");
    }

    #[test]
    fn parses_mcp_config_with_server_url_alias() {
        let raw = r#"{"mcpServers":{"remote":{"serverUrl":"https://example.com/mcp"},"local":{"command":"demo-mcp","args":["--stdio"]}}}"#;
        let cfg: McpConfigFile = serde_json::from_str(raw).unwrap();
        assert!(cfg.mcp_servers["remote"].is_http());
        assert!(!cfg.mcp_servers["local"].is_http());
    }
}
