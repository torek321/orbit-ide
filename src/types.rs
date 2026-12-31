use std::collections::HashMap;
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
            ProviderKind::Gemini => "gemini-helium",
            ProviderKind::Ollama => "qwen2.5-coder:latest",
        }
    }

    pub fn suggested_models(&self) -> &'static [&'static str] {
        match self {
            ProviderKind::Gemini => &[
                "gemini-4-neon",
                "gemini-4-carbon",
                "gemini-helium",
                "gemini-4-hydrogen",
                "gemini-3.5-flash-lite",
                "gemini-3.1-flash-lite",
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
            ProviderKind::Gemini,
            ProviderKind::Anthropic,
            ProviderKind::OpenAiCompatible,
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
        ThinkingLevel::High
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
    ProceedInSandbox,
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
            PermissionMode::ProceedInSandbox => "Proceed in Sandbox",
            PermissionMode::Turbo => "Turbo",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            PermissionMode::AskReview => "Revisión",
            PermissionMode::Default => "Preguntar",
            PermissionMode::ProceedInSandbox => "Sandbox",
            PermissionMode::Turbo => "Turbo",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            PermissionMode::AskReview => "Todos los comandos y escrituras requieren aprobación.",
            PermissionMode::Default => "Pregunta antes de operaciones sensibles (escribir / ejecutar).",
            PermissionMode::ProceedInSandbox => "Ejecuta comandos automáticamente dentro del sandbox aislado.",
            PermissionMode::Turbo => "Ejecuta todos los comandos permitidos sin preguntar.",
        }
    }

    pub fn all() -> &'static [PermissionMode] {
        &[
            PermissionMode::AskReview,
            PermissionMode::Default,
            PermissionMode::ProceedInSandbox,
            PermissionMode::Turbo,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccessPolicy {
    Allow,
    Ask,
    Deny,
}

impl Default for AccessPolicy {
    fn default() -> Self {
        AccessPolicy::Ask
    }
}

impl AccessPolicy {
    pub fn label(&self) -> &'static str {
        match self {
            AccessPolicy::Allow => "Permitir",
            AccessPolicy::Ask => "Preguntar",
            AccessPolicy::Deny => "Denegar",
        }
    }

    pub fn all() -> &'static [AccessPolicy] {
        &[AccessPolicy::Allow, AccessPolicy::Ask, AccessPolicy::Deny]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityPolicy {
    #[serde(default)]
    pub tool_policy: PermissionMode,
    #[serde(default)]
    pub non_workspace_access: AccessPolicy,
    #[serde(default = "default_internet_policy")]
    pub internet_policy: AccessPolicy,
    #[serde(default = "default_true")]
    pub sandbox_enabled: bool,
    #[serde(default = "default_timeout_secs")]
    pub command_timeout_secs: u64,
    #[serde(default)]
    pub command_allowlist: Vec<String>,
    #[serde(default = "default_denylist")]
    pub command_denylist: Vec<String>,
    #[serde(default)]
    pub permission_grants: Vec<PermissionGrant>,
}

fn default_internet_policy() -> AccessPolicy {
    AccessPolicy::Allow
}
fn default_true() -> bool {
    true
}
fn default_timeout_secs() -> u64 {
    60
}
fn default_denylist() -> Vec<String> {
    vec![
        "rm -rf /".to_string(),
        "format c:".to_string(),
        "mkfs".to_string(),
        "shutdown".to_string(),
        "reboot".to_string(),
    ]
}

impl Default for SecurityPolicy {
    fn default() -> Self {
        Self {
            tool_policy: PermissionMode::Default,
            non_workspace_access: AccessPolicy::Ask,
            internet_policy: AccessPolicy::Allow,
            sandbox_enabled: true,
            command_timeout_secs: 60,
            command_allowlist: vec!["cargo check".to_string(), "cargo test".to_string()],
            command_denylist: default_denylist(),
            permission_grants: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecurityOverrides {
    pub tool_policy: Option<PermissionMode>,
    pub non_workspace_access: Option<AccessPolicy>,
    pub internet_policy: Option<AccessPolicy>,
    pub sandbox_enabled: Option<bool>,
    #[serde(default)]
    pub permission_grants: Vec<PermissionGrant>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionGrant {
    pub tool: String,
    pub pattern: String,
    pub allow: bool,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ModelSelectorStyle {
    #[default]
    PeriodicTable,
    Classic,
}

impl ModelSelectorStyle {
    pub fn label(self) -> &'static str {
        match self {
            ModelSelectorStyle::PeriodicTable => "Tabla periódica",
            ModelSelectorStyle::Classic => "Clásico",
        }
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
    pub is_orchestrator: bool,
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
            is_orchestrator: false,
            default_thinking: ThinkingLevel::High,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "gemini-4-carbon",
            display_name: "Gemini Carbon",
            provider: ProviderKind::Gemini,
            is_new: true,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::Medium,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "gemini-helium",
            display_name: "Gemini Helium",
            provider: ProviderKind::Gemini,
            is_new: true,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::Low,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "gemini-4-hydrogen",
            display_name: "Gemini Hydrogen",
            provider: ProviderKind::Gemini,
            is_new: false,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::High,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "orchestrator-neon",
            display_name: "Orchestrator (Neon)",
            provider: ProviderKind::Gemini,
            is_new: true,
            is_orchestrator: true,
            default_thinking: ThinkingLevel::High,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "orchestrator-carbon",
            display_name: "Orchestrator (Carbon)",
            provider: ProviderKind::Gemini,
            is_new: true,
            is_orchestrator: true,
            default_thinking: ThinkingLevel::Medium,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "gemini-3.5-flash-lite",
            display_name: "Gemini 3.5 Flash-Lite",
            provider: ProviderKind::Gemini,
            is_new: false,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::Low,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "gemini-3.1-flash-lite",
            display_name: "Gemini 3.1 Flash-Lite",
            provider: ProviderKind::Gemini,
            is_new: false,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::Low,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "claude-opus-5-5",
            display_name: "Claude Opus 5.5",
            provider: ProviderKind::Anthropic,
            is_new: false,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::Medium,
            context_window: 200_000,
        },
        ModelOption {
            id: "claude-3-7-sonnet-latest",
            display_name: "Claude 3.7 Sonnet",
            provider: ProviderKind::Anthropic,
            is_new: false,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::Medium,
            context_window: 200_000,
        },
        ModelOption {
            id: "claude-3-5-haiku-latest",
            display_name: "Claude 3.5 Haiku",
            provider: ProviderKind::Anthropic,
            is_new: false,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::Low,
            context_window: 200_000,
        },
        ModelOption {
            id: "gpt-4o",
            display_name: "GPT-4o",
            provider: ProviderKind::OpenAiCompatible,
            is_new: false,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::Medium,
            context_window: 128_000,
        },
        ModelOption {
            id: "gpt-4.1",
            display_name: "GPT-4.1",
            provider: ProviderKind::OpenAiCompatible,
            is_new: false,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::Medium,
            context_window: 1_048_576,
        },
        ModelOption {
            id: "o3-mini",
            display_name: "o3-mini",
            provider: ProviderKind::OpenAiCompatible,
            is_new: false,
            is_orchestrator: false,
            default_thinking: ThinkingLevel::High,
            context_window: 200_000,
        },
    ]
}

pub fn model_context_window(model_id: &str) -> u64 {
    if let Some(m) = catalog_models().iter().find(|m| m.id == model_id) {
        return m.context_window;
    }
    if model_id.starts_with("gemini") || model_id.starts_with("orchestrator") {
        1_048_576
    } else if model_id.starts_with("claude") {
        200_000
    } else {
        128_000
    }
}

/// Resolve virtual Orchestrator model aliases into real planner/executor API model IDs.
pub fn resolve_api_model(model_id: &str) -> (&str, Option<&'static str>) {
    match model_id {
        "orchestrator-neon" => ("gemini-4-neon", Some("gemini-helium")),
        "orchestrator-carbon" => ("gemini-4-carbon", Some("gemini-helium")),
        other => (other, None),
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
    #[serde(default = "default_true")]
    pub streaming: bool,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            kind: ProviderKind::Gemini,
            base_url: ProviderKind::Gemini.default_base_url().to_string(),
            model: ProviderKind::Gemini.default_model().to_string(),
            api_key: String::new(),
            temperature: 0.2,
            max_tool_rounds: 10,
            thinking_level: ThinkingLevel::High,
            streaming: true,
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
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub mime_type: String,
    pub path: Option<String>,
    pub size_bytes: usize,
    pub data_base64: String,
    pub is_image: bool,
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
pub struct ModifiedFileEntry {
    pub path: String,
    pub added_lines: usize,
    pub removed_lines: usize,
    pub diff: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub role: Role,
    pub content: String,
    pub tool_name: Option<String>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    pub timestamp: DateTime<Utc>,
    #[serde(default)]
    pub is_streaming: bool,
}

impl ChatMessage {
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role,
            content: content.into(),
            tool_name: None,
            attachments: Vec::new(),
            timestamp: Utc::now(),
            is_streaming: false,
        }
    }

    pub fn with_attachments(
        role: Role,
        content: impl Into<String>,
        attachments: Vec<Attachment>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role,
            content: content.into(),
            tool_name: None,
            attachments,
            timestamp: Utc::now(),
            is_streaming: false,
        }
    }

    pub fn tool(name: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role: Role::Tool,
            content: content.into(),
            tool_name: Some(name.into()),
            attachments: Vec::new(),
            timestamp: Utc::now(),
            is_streaming: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepStatus {
    Pending,
    InProgress,
    Done,
    Failed,
    Skipped,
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
    #[serde(default)]
    pub kind: String,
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
    pub scope: String,
    pub body: String,
    pub active: bool,
    #[serde(default)]
    pub is_builtin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleInfo {
    pub name: String,
    pub path: String,
    pub scope: String,
    pub description: String,
    pub content: String,
    pub truncated: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomAgentDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub system_prompt: String,
    pub model: Option<String>,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginInfo {
    pub dir_name: String,
    pub name: String,
    pub description: String,
    pub path: String,
    pub author: Option<String>,
    pub enabled: bool,
    pub skills_count: usize,
    pub rules_count: usize,
    pub hooks_count: usize,
    pub mcp_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubagentState {
    Running,
    Idle,
    Completed,
    Failed,
    Killed,
}

impl SubagentState {
    pub fn label(&self) -> &'static str {
        match self {
            SubagentState::Running => "running",
            SubagentState::Idle => "idle",
            SubagentState::Completed => "done",
            SubagentState::Failed => "error",
            SubagentState::Killed => "killed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentRecord {
    pub id: String,
    pub role: String,
    pub prompt: String,
    pub model: String,
    pub state: SubagentState,
    pub output: String,
    pub messages: Vec<String>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskState {
    Running,
    Completed,
    Failed,
    Killed,
}

impl TaskState {
    pub fn label(&self) -> &'static str {
        match self {
            TaskState::Running => "running",
            TaskState::Completed => "done",
            TaskState::Failed => "error",
            TaskState::Killed => "killed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackgroundTaskRecord {
    pub id: String,
    pub command: String,
    pub cwd: String,
    pub state: TaskState,
    pub output: String,
    pub exit_code: Option<i32>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduleKind {
    OneOff,
    Cron,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduledTaskState {
    Active,
    Paused,
    Completed,
    Error,
}

impl ScheduledTaskState {
    pub fn label(&self) -> &'static str {
        match self {
            ScheduledTaskState::Active => "active",
            ScheduledTaskState::Paused => "paused",
            ScheduledTaskState::Completed => "completed",
            ScheduledTaskState::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledTask {
    pub id: String,
    pub name: String,
    pub prompt: String,
    pub project_id: Option<String>,
    pub kind: ScheduleKind,
    pub cron_expr: String,
    pub fire_at: Option<DateTime<Utc>>,
    pub timezone: String,
    pub state: ScheduledTaskState,
    pub last_run: Option<DateTime<Utc>>,
    pub last_result: String,
    pub run_count: u64,
    #[serde(default)]
    pub logs: Vec<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub overrides: SecurityOverrides,
    pub created_at: DateTime<Utc>,
}

impl Project {
    pub fn new(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            path: path.into(),
            overrides: SecurityOverrides::default(),
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    #[serde(default)]
    pub project_id: Option<String>,
    pub title: String,
    pub workspace: String,
    pub messages: Vec<ChatMessage>,
    pub tool_log: Vec<ToolRecord>,
    pub steps: Vec<StepItem>,
    pub artifacts: Vec<Artifact>,
    #[serde(default)]
    pub modified_files: Vec<ModifiedFileEntry>,
    #[serde(default)]
    pub subagents: Vec<SubagentRecord>,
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
            project_id: None,
            title: "Nueva conversación".to_string(),
            workspace: workspace.into(),
            messages: vec![ChatMessage::new(
                Role::Assistant,
                "Hola, soy **Orbit**. Puedo inspeccionar y editar tu proyecto, ejecutar comandos en sandbox, lanzar subagentes, usar `SKILL.md` / Rules / Hooks / MCP y programar tareas.\n\n> [!TIP]\n> Escribe `/` para ver comandos rápidos o `@` para adjuntar archivos, conversaciones, reglas o herramientas MCP.",
            )],
            tool_log: Vec::new(),
            steps: Vec::new(),
            artifacts: Vec::new(),
            modified_files: Vec::new(),
            subagents: Vec::new(),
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
    pub projects: Vec<Project>,
    #[serde(default)]
    pub active_project_id: Option<String>,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default = "default_chat_width")]
    pub conversation_width: f32,
    #[serde(default)]
    pub security: SecurityPolicy,
    #[serde(default)]
    pub scheduled_tasks: Vec<ScheduledTask>,
    #[serde(default)]
    pub plugin_enabled: HashMap<String, bool>,
    #[serde(default = "default_true")]
    pub notifications_enabled: bool,
    #[serde(default)]
    pub interface_layout: InterfaceLayout,
    #[serde(default)]
    pub shortcuts: ShortcutConfig,
    #[serde(default)]
    pub background: CustomBackgroundConfig,
    #[serde(default)]
    pub mcp_enabled: HashMap<String, bool>,
    #[serde(default = "default_true")]
    pub show_telemetry_bar: bool,
    #[serde(default)]
    pub prevent_sleep: bool,
    #[serde(default)]
    pub keep_in_background: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub model_selector_style: ModelSelectorStyle,
    #[serde(default)]
    pub reduced_motion: bool,
    // Legacy fields preserved for backward compatibility when loading older state.json
    #[serde(default)]
    pub permissions: Option<PermissionMode>,
    #[serde(default)]
    pub default_permissions: Option<PermissionMode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InterfaceLayout {
    Knowledge,
    #[default]
    Engineering,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SendShortcut {
    #[default]
    Enter,
    CtrlEnter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum QueueMode {
    #[default]
    Queue,
    Immediate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutConfig {
    #[serde(default)]
    pub send_message: SendShortcut,
    #[serde(default)]
    pub queue_mode: QueueMode,
    #[serde(default = "default_key_n")]
    pub new_chat_key: String,
    #[serde(default = "default_key_b")]
    pub toggle_panel_key: String,
    #[serde(default = "default_key_comma")]
    pub open_settings_key: String,
    #[serde(default = "default_key_p")]
    pub open_plugins_key: String,
}

fn default_key_n() -> String {
    "N".to_string()
}
fn default_key_b() -> String {
    "B".to_string()
}
fn default_key_comma() -> String {
    ",".to_string()
}
fn default_key_p() -> String {
    "P".to_string()
}

impl Default for ShortcutConfig {
    fn default() -> Self {
        Self {
            send_message: SendShortcut::Enter,
            queue_mode: QueueMode::Queue,
            new_chat_key: default_key_n(),
            toggle_panel_key: default_key_b(),
            open_settings_key: default_key_comma(),
            open_plugins_key: default_key_p(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BackgroundKind {
    #[default]
    None,
    CustomImage,
    AnimatedAurora,
    AnimatedStarfield,
    AnimatedGradient,
    AnimatedBlackHole,
    AnimatedSaturn,
    AnimatedNebula,
    AnimatedSolarSystem,
    AnimatedMeteorShower,
    AnimatedBlueEarth,
    AnimatedMonoBlackHole,
}

impl BackgroundKind {
    pub fn all() -> &'static [Self] {
        &[
            Self::None,
            Self::AnimatedBlackHole,
            Self::AnimatedBlueEarth,
            Self::AnimatedMeteorShower,
            Self::AnimatedMonoBlackHole,
            Self::AnimatedNebula,
            Self::AnimatedGradient,
            Self::CustomImage,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Ninguno",
            Self::AnimatedBlackHole => "Horizonte de sucesos",
            Self::AnimatedBlueEarth | Self::AnimatedAurora | Self::AnimatedSolarSystem => "Tierra azul",
            Self::AnimatedMeteorShower => "Estrella fugaz",
            Self::AnimatedMonoBlackHole | Self::AnimatedSaturn | Self::AnimatedStarfield => {
                "Singularidad monocroma"
            }
            Self::AnimatedNebula => "Nebulosa violeta",
            Self::AnimatedGradient => "Gradiente vivo",
            Self::CustomImage => "Imagen / GIF / MP4",
        }
    }

    /// Maps legacy preset variants from older configs onto the current 5 default themes.
    pub fn canonical(self) -> Self {
        match self {
            Self::AnimatedAurora | Self::AnimatedSolarSystem => Self::AnimatedBlueEarth,
            Self::AnimatedSaturn | Self::AnimatedStarfield => Self::AnimatedMonoBlackHole,
            other => other,
        }
    }

    pub fn is_animated_procedural(self) -> bool {
        matches!(
            self,
            Self::AnimatedAurora
                | Self::AnimatedStarfield
                | Self::AnimatedGradient
                | Self::AnimatedBlackHole
                | Self::AnimatedSaturn
                | Self::AnimatedNebula
                | Self::AnimatedSolarSystem
                | Self::AnimatedMeteorShower
                | Self::AnimatedBlueEarth
                | Self::AnimatedMonoBlackHole
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomBackgroundConfig {
    #[serde(default)]
    pub kind: BackgroundKind,
    #[serde(default)]
    pub path: String,
    #[serde(default = "default_dim_opacity")]
    pub dim_opacity: f32,
    #[serde(default = "default_sidebar_opacity")]
    pub sidebar_opacity: f32,
    #[serde(default = "default_card_opacity")]
    pub card_opacity: f32,
    #[serde(default = "default_true")]
    pub auto_text_color: bool,
    #[serde(default = "default_anim_speed")]
    pub animation_speed: f32,
    #[serde(default = "default_true")]
    pub animation_enabled: bool,
}

fn default_dim_opacity() -> f32 {
    0.35
}
fn default_sidebar_opacity() -> f32 {
    0.62
}
fn default_card_opacity() -> f32 {
    0.80
}
fn default_anim_speed() -> f32 {
    1.0
}

impl Default for CustomBackgroundConfig {
    fn default() -> Self {
        Self {
            kind: BackgroundKind::None,
            path: String::new(),
            dim_opacity: default_dim_opacity(),
            sidebar_opacity: default_sidebar_opacity(),
            card_opacity: default_card_opacity(),
            auto_text_color: true,
            animation_speed: default_anim_speed(),
            animation_enabled: true,
        }
    }
}

fn default_chat_width() -> f32 {
    920.0
}

impl AppStateData {
    pub fn default_with_workspace(workspace: String) -> Self {
        let proj_name = std::path::Path::new(&workspace)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Workspace".to_string());
        let project = Project::new(proj_name, &workspace);
        let proj_id = project.id.clone();

        let mut session = Session::new(&workspace);
        session.project_id = Some(proj_id.clone());
        let id = session.id.clone();

        Self {
            provider: ProviderConfig::default(),
            workspace: workspace.clone(),
            skill_roots: vec![
                format!("{workspace}/.agents/skills"),
                format!("{workspace}/app-cloning-tools"),
            ],
            sessions: vec![session],
            active_session_id: id,
            projects: vec![project],
            active_project_id: Some(proj_id),
            theme: ThemeMode::Dark,
            conversation_width: 920.0,
            security: SecurityPolicy::default(),
            scheduled_tasks: Vec::new(),
            plugin_enabled: HashMap::new(),
            notifications_enabled: true,
            interface_layout: InterfaceLayout::Engineering,
            shortcuts: ShortcutConfig::default(),
            background: CustomBackgroundConfig::default(),
            mcp_enabled: HashMap::new(),
            show_telemetry_bar: true,
            prevent_sleep: false,
            keep_in_background: false,
            auto_check_updates: true,
            model_selector_style: ModelSelectorStyle::PeriodicTable,
            reduced_motion: false,
            permissions: None,
            default_permissions: None,
        }
    }

    pub fn active_project(&self) -> Option<&Project> {
        let pid = self.active_project_id.as_deref()?;
        self.projects.iter().find(|p| p.id == pid)
    }

    pub fn active_project_mut(&mut self) -> Option<&mut Project> {
        let pid = self.active_project_id.clone()?;
        self.projects.iter_mut().find(|p| p.id == pid)
    }

    pub fn effective_tool_policy(&self) -> PermissionMode {
        self.active_project()
            .and_then(|p| p.overrides.tool_policy)
            .unwrap_or(self.security.tool_policy)
    }
}

#[derive(Debug, Clone)]
pub enum ApprovalDecision {
    AllowOnce,
    AllowAlwaysInProject,
    Deny,
}

#[derive(Debug, Clone)]
pub struct ApprovalRequest {
    pub tool_name: String,
    pub reason: String,
    pub arguments: String,
    pub reply_tx: Sender<ApprovalDecision>,
}

#[derive(Debug, Clone)]
pub struct QuestionRequest {
    pub question: String,
    pub options: Vec<String>,
    pub allow_multi: bool,
    pub reply_tx: Sender<Option<String>>,
}

#[derive(Debug, Clone)]
pub enum AgentEvent {
    Status(String),
    StreamStart,
    StreamDelta(String),
    StreamEnd,
    StepUpdate(Vec<StepItem>),
    MetricsUpdate(UsageMetrics),
    ApprovalRequired(ApprovalRequest),
    QuestionRequired(QuestionRequest),
    ToolExecuted(ToolRecord),
    ArtifactCreated(Artifact),
    ModifiedFile(ModifiedFileEntry),
    SubagentUpdated(SubagentRecord),
    MessageAdded(ChatMessage),
    Notification(String),
    Finished(Result<(), String>),
}
