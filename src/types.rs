use std::sync::mpsc::Sender;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderKind {
    OpenAiCompatible,
    Anthropic,
    Gemini,
    Ollama,
}

impl ProviderKind {
    pub fn label(&self) -> &'static str {
        match self {
            ProviderKind::OpenAiCompatible => "OpenAI Compatible",
            ProviderKind::Anthropic => "Anthropic (Claude)",
            ProviderKind::Gemini => "Google Gemini",
            ProviderKind::Ollama => "Ollama (Local)",
        }
    }

    pub fn default_base_url(&self) -> &'static str {
        match self {
            ProviderKind::OpenAiCompatible => "https://api.openai.com/v1",
            ProviderKind::Anthropic => "https://api.anthropic.com/v1",
            ProviderKind::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            ProviderKind::Ollama => "http://localhost:11434/v1",
        }
    }

    pub fn default_model(&self) -> &'static str {
        match self {
            ProviderKind::OpenAiCompatible => "gpt-4o",
            ProviderKind::Anthropic => "claude-3-7-sonnet-latest",
            ProviderKind::Gemini => "gemini-4-neon",
            ProviderKind::Ollama => "qwen2.5-coder:latest",
        }
    }

    pub fn suggested_models(&self) -> &'static [&'static str] {
        match self {
            ProviderKind::Gemini => &[
                "gemini-4-neon",
                "gemini-helium",
                "gemini-4-carbon",
                "gemini-4-hydrogen",
                "gemini-3.5-flash-lite",
            ],
            ProviderKind::OpenAiCompatible => &["gpt-4o", "gpt-4.1", "o3-mini"],
            ProviderKind::Anthropic => &["claude-3-7-sonnet-latest", "claude-3-5-haiku-latest"],
            ProviderKind::Ollama => &[
                "qwen2.5-coder:latest",
                "llama3.3:latest",
                "deepseek-coder-v2:latest",
            ],
        }
    }

    pub fn all() -> &'static [ProviderKind] {
        &[
            ProviderKind::OpenAiCompatible,
            ProviderKind::Anthropic,
            ProviderKind::Gemini,
            ProviderKind::Ollama,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThinkingLevel {
    Low,
    Medium,
    High,
    Extra,
}

impl Default for ThinkingLevel {
    fn default() -> Self {
        ThinkingLevel::Medium
    }
}

impl ThinkingLevel {
    pub fn label(&self) -> &'static str {
        match self {
            ThinkingLevel::Low => "Low",
            ThinkingLevel::Medium => "Medium",
            ThinkingLevel::High => "High",
            ThinkingLevel::Extra => "Extra",
        }
    }

    pub fn api_value(&self) -> &'static str {
        match self {
            ThinkingLevel::Low => "low",
            ThinkingLevel::Medium => "medium",
            ThinkingLevel::High => "high",
            ThinkingLevel::Extra => "xhigh",
        }
    }

    pub fn index(&self) -> usize {
        match self {
            ThinkingLevel::Low => 0,
            ThinkingLevel::Medium => 1,
            ThinkingLevel::High => 2,
            ThinkingLevel::Extra => 3,
        }
    }

    pub fn from_index(i: usize) -> Self {
        match i {
            0 => ThinkingLevel::Low,
            1 => ThinkingLevel::Medium,
            2 => ThinkingLevel::High,
            _ => ThinkingLevel::Extra,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionMode {
    AskReview,
    Default,
    Turbo,
}

impl Default for PermissionMode {
    fn default() -> Self {
        PermissionMode::Default
    }
}

impl PermissionMode {
    pub fn label(&self) -> &'static str {
        match self {
            PermissionMode::AskReview => "Solicitar revisión",
            PermissionMode::Default => "Predeterminado",
            PermissionMode::Turbo => "Turbo",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            PermissionMode::AskReview => "Revisión",
            PermissionMode::Default => "Preguntar",
            PermissionMode::Turbo => "Turbo",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            PermissionMode::AskReview => "Todos los comandos requieren aprobación.",
            PermissionMode::Default => "Preguntar antes de realizar operaciones sensibles.",
            PermissionMode::Turbo => "Ejecutar todos los comandos sin restricciones.",
        }
    }

    pub fn requires_approval(&self, tool_name: &str) -> bool {
        match self {
            PermissionMode::Turbo => false,
            PermissionMode::AskReview => tool_name != "update_steps",
            PermissionMode::Default => matches!(tool_name, "write_file" | "run_command"),
        }
    }

    pub fn all() -> &'static [PermissionMode] {
        &[
            PermissionMode::AskReview,
            PermissionMode::Default,
            PermissionMode::Turbo,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
    Classic,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::Dark
    }
}

impl ThemeMode {
    pub fn label(&self) -> &'static str {
        match self {
            ThemeMode::Dark => "Oscuro",
            ThemeMode::Light => "Claro",
            ThemeMode::System => "Sistema",
            ThemeMode::Classic => "Clásico",
        }
    }

    pub fn all() -> &'static [ThemeMode] {
        &[
            ThemeMode::Dark,
            ThemeMode::Light,
            ThemeMode::System,
            ThemeMode::Classic,
        ]
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageMetrics {
    pub tokens_per_sec: f32,
    pub cache_hit_pct: f32,
    pub context_pct: f32,
    pub prompt_tokens: u64,
    pub cached_tokens: u64,
    pub output_tokens: u64,
    pub context_window: u64,
}

#[derive(Debug, Clone)]
pub struct ModelOption {
    pub id: &'static str,
    pub display_name: &'static str,
    pub provider: ProviderKind,
    pub is_new: bool,
    pub default_thinking: ThinkingLevel,
    pub context_window: u64,
}

pub fn catalog_models() -> &'static [ModelOption] {
    &[
        ModelOption {
            id: "gemini-4-neon",
            display_name: "Gemini Neon",
            provider: ProviderKind::Gemini,
            is_new: true,
            default_thinking: ThinkingLevel::High,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "gemini-4-carbon",
            display_name: "Gemini Carbon",
            provider: ProviderKind::Gemini,
            is_new: true,
            default_thinking: ThinkingLevel::Medium,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "gemini-helium",
            display_name: "Gemini Helium",
            provider: ProviderKind::Gemini,
            is_new: true,
            default_thinking: ThinkingLevel::Medium,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "gemini-4-hydrogen",
            display_name: "Gemini Hydrogen",
            provider: ProviderKind::Gemini,
            is_new: false,
            default_thinking: ThinkingLevel::High,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "gemini-3.5-flash-lite",
            display_name: "Gemini 3.5 Flash-Lite",
            provider: ProviderKind::Gemini,
            is_new: false,
            default_thinking: ThinkingLevel::Low,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "claude-opus-5-5",
            display_name: "Claude Opus 5.5",
            provider: ProviderKind::Anthropic,
            is_new: false,
            default_thinking: ThinkingLevel::Medium,
            context_window: 200_000,
        },
        ModelOption {
            id: "claude-3-7-sonnet-latest",
            display_name: "Claude 3.7 Sonnet",
            provider: ProviderKind::Anthropic,
            is_new: false,
            default_thinking: ThinkingLevel::Medium,
            context_window: 200_000,
        },
        ModelOption {
            id: "gpt-4o",
            display_name: "GPT-4o",
            provider: ProviderKind::OpenAiCompatible,
            is_new: false,
            default_thinking: ThinkingLevel::Medium,
            context_window: 128_000,
        },
    ]
}

pub fn model_context_window(model_id: &str) -> u64 {
    if let Some(m) = catalog_models().iter().find(|m| m.id == model_id) {
        return m.context_window;
    }
    if model_id.starts_with("gemini") {
        1_048_576
    } else if model_id.starts_with("claude") {
        200_000
    } else {
        128_000
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub kind: ProviderKind,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub temperature: f32,
    pub max_tool_rounds: usize,
    #[serde(default)]
    pub thinking_level: ThinkingLevel,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            kind: ProviderKind::Gemini,
            base_url: ProviderKind::Gemini.default_base_url().to_string(),
            model: ProviderKind::Gemini.default_model().to_string(),
            api_key: String::new(),
            temperature: 0.2,
            max_tool_rounds: 8,
            thinking_level: ThinkingLevel::High,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    User,
    Assistant,
    Tool,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRecord {
    pub id: String,
    pub name: String,
    pub arguments: String,
    pub output: String,
    pub ok: bool,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub role: Role,
    pub content: String,
    pub tool_name: Option<String>,
    pub timestamp: DateTime<Utc>,
}

impl ChatMessage {
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role,
            content: content.into(),
            tool_name: None,
            timestamp: Utc::now(),
        }
    }

    pub fn tool(name: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role: Role::Tool,
            content: content.into(),
            tool_name: Some(name.into()),
            timestamp: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepStatus {
    Pending,
    InProgress,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepItem {
    pub title: String,
    pub status: StepStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub id: String,
    pub title: String,
    pub path: Option<String>,
    pub content: String,
    pub diff: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInfo {
    pub name: String,
    pub description: String,
    pub path: String,
    pub body: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub workspace: String,
    pub messages: Vec<ChatMessage>,
    pub tool_log: Vec<ToolRecord>,
    pub steps: Vec<StepItem>,
    pub artifacts: Vec<Artifact>,
    #[serde(default)]
    pub metrics: UsageMetrics,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Session {
    pub fn new(workspace: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title: "Nueva sesión".to_string(),
            workspace: workspace.into(),
            messages: vec![ChatMessage::new(
                Role::Assistant,
                "Hola, soy Orbit. Puedo leer y editar tu proyecto, ejecutar comandos, usar tus skills SKILL.md y adaptar mi nivel de razonamiento.",
            )],
            tool_log: Vec::new(),
            steps: Vec::new(),
            artifacts: Vec::new(),
            metrics: UsageMetrics::default(),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStateData {
    pub provider: ProviderConfig,
    pub workspace: String,
    pub skill_roots: Vec<String>,
    pub sessions: Vec<Session>,
    pub active_session_id: String,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub permissions: PermissionMode,
    #[serde(default)]
    pub default_permissions: PermissionMode,
}

impl AppStateData {
    pub fn default_with_workspace(workspace: String) -> Self {
        let session = Session::new(&workspace);
        let id = session.id.clone();
        Self {
            provider: ProviderConfig::default(),
            workspace: workspace.clone(),
            skill_roots: vec![
                format!("{workspace}/app-cloning-tools"),
                "/home/antigravity/app-cloning-tools".to_string(),
            ],
            sessions: vec![session],
            active_session_id: id,
            theme: ThemeMode::Dark,
            permissions: PermissionMode::Default,
            default_permissions: PermissionMode::Default,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ApprovalRequest {
    pub tool_name: String,
    pub arguments: String,
    pub reply_tx: Sender<bool>,
}

#[derive(Debug, Clone)]
pub enum AgentEvent {
    Status(String),
    StepUpdate(Vec<StepItem>),
    MetricsUpdate(UsageMetrics),
    ApprovalRequired(ApprovalRequest),
    ToolExecuted(ToolRecord),
    ArtifactCreated(Artifact),
    MessageAdded(ChatMessage),
    Finished(Result<(), String>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_mode_enforces_rules() {
        assert!(!PermissionMode::Turbo.requires_approval("run_command"));
        assert!(!PermissionMode::Turbo.requires_approval("write_file"));

        assert!(PermissionMode::Default.requires_approval("run_command"));
        assert!(PermissionMode::Default.requires_approval("write_file"));
        assert!(!PermissionMode::Default.requires_approval("read_file"));
        assert!(!PermissionMode::Default.requires_approval("list_dir"));

        assert!(PermissionMode::AskReview.requires_approval("read_file"));
        assert!(PermissionMode::AskReview.requires_approval("run_command"));
        assert!(!PermissionMode::AskReview.requires_approval("update_steps"));
    }
}

