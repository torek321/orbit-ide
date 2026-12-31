pub mod aux_pane;
pub mod background;
pub mod bg_shader;
pub mod chat;
pub mod markdown;
pub mod modals;
pub mod periodic_selector;
pub mod plugins;
pub mod scheduler;
pub mod settings;
pub mod sidebar;
pub mod space_bg;
pub mod theme;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Utc;
use eframe::egui::{self, RichText, Stroke};

use crate::agent::agent_loop::{run_agent_turn, AgentTurnParams};
use crate::agent::artifacts::create_artifact;
use crate::agent::subagents::SubagentManager;
use crate::agent::tasks::TaskManager;
use crate::customizations::hooks::{load_hooks, HooksMap};
use crate::customizations::mcp::{discover_server, load_mcp_config, McpConfigFile, McpServerStatus};
use crate::customizations::plugins::{load_custom_agents, load_plugins};
use crate::customizations::rules::{build_active_rules_prompt, load_rules};
use crate::customizations::skills::{build_active_skills_prompt, load_skills_with_precedence};
use crate::icons::{draw_black_hole_icon, paint_icon_box};
use crate::mentions::resolve_mentions_context;
use crate::provider::{fetch_available_models, single_shot_text};
use crate::scheduler::is_task_due;
use crate::security::permissions::EffectiveSecurity;
use crate::slash_commands::expand_slash_prompt;
use crate::store::{load_state, save_state};
use crate::terminal::TerminalState;
use crate::tools::unified_diff_stats;
use crate::types::{
    catalog_models, AgentEvent, AppStateData, ApprovalDecision, ApprovalRequest, Attachment,
    ChatMessage, CustomAgentDef, ModifiedFileEntry, PermissionGrant, PluginInfo, QuestionRequest,
    Role, RuleInfo, ScheduleKind, ScheduledTaskState, Session, SkillInfo, ThemeMode,
};
use crate::ui::aux_pane::{render_aux_pane, AuxTab};
use crate::ui::background::BackgroundEngine;
use crate::ui::chat::render_chat_view;
use crate::ui::modals::{
    render_model_menu, render_permissions_menu, render_question_modal, render_usage_window,
};
use crate::ui::plugins::{render_plugins_view, PluginsTab};
use crate::ui::scheduler::render_scheduler_view;
use crate::ui::settings::{render_projects_view, render_settings_view, SettingsSection};
use crate::ui::sidebar::{render_sidebar, MainView};
use crate::ui::theme::{detect_system_light_theme, Palette};

pub struct OrbitApp {
    pub state: AppStateData,
    pub skills: Vec<SkillInfo>,
    pub rules: Vec<RuleInfo>,
    pub plugins: Vec<PluginInfo>,
    pub custom_agents: Vec<CustomAgentDef>,
    pub hooks: HooksMap,
    pub mcp_config: McpConfigFile,
    pub mcp_config_raw: String,
    pub mcp_statuses: Vec<McpServerStatus>,

    pub active_view: MainView,
    pub aux_tab: AuxTab,
    pub plugins_tab: PluginsTab,
    pub show_aux_panel: bool,
    pub show_model_menu: bool,
    pub show_permissions_menu: bool,
    pub show_usage_window: bool,
    pub show_command_palette: bool,
    pub palette_query: String,
    pub palette_selected: usize,

    pub status_text: String,
    pub toast_message: Option<(String, Instant)>,
    pub is_busy: bool,
    pub busy_started_at: Option<Instant>,
    pub event_rx: Option<Receiver<AgentEvent>>,
    pub pending_approval: Option<ApprovalRequest>,
    pub pending_question: Option<QuestionRequest>,
    pub question_selected: Vec<String>,
    pub question_custom_input: String,
    pub streaming_msg_idx: Option<usize>,

    pub tasks: TaskManager,
    pub subagents: SubagentManager,
    pub terminal: TerminalState,

    // Composer
    pub prompt_input: String,
    pub pending_attachments: Vec<Attachment>,
    pub scroll_to_bottom: bool,

    // Sidebar state
    pub history_search: String,
    pub renaming_session_id: Option<String>,
    pub rename_buffer: String,

    // Editor / files
    pub current_dir: PathBuf,
    pub dir_entries: Vec<(String, PathBuf, bool)>,
    pub open_file_path: Option<PathBuf>,
    pub editor_original: String,
    pub editor_buffer: String,
    pub selected_artifact_idx: Option<usize>,

    // Projects form
    pub new_project_name: String,
    pub new_project_path: String,

    // Plugins / Skills form
    pub migration_summary: Option<String>,
    pub new_skill_name: String,
    pub new_skill_desc: String,
    pub new_skill_body: String,

    // Scheduler form
    pub new_task_name: String,
    pub new_task_prompt: String,
    pub new_task_kind: ScheduleKind,
    pub new_task_cron: String,
    pub new_task_delay_mins: u32,
    pub new_task_tz: String,
    last_scheduler_tick: Instant,

    // Model fetch
    pub fetched_models: Vec<String>,
    pub model_fetch_status: Option<String>,
    pub model_fetch_rx: Option<Receiver<Result<Vec<String>, String>>>,

    // Background scheduler & MCP discovery
    scheduler_tx: mpsc::Sender<(String, Result<String, String>)>,
    scheduler_rx: Receiver<(String, Result<String, String>)>,
    scheduler_pending: usize,
    pub mcp_discover_rx: Option<Receiver<(bool, Vec<McpServerStatus>)>>,
    customizations_rx: Option<Receiver<LoadedCustomizations>>,
    update_rx: Option<Receiver<Option<String>>>,

    // Settings & MCP list UI state
    pub settings_section: SettingsSection,
    pub settings_search: String,
    pub show_mcp_json_editor: bool,
    pub show_mcp_add_form: bool,
    pub new_mcp_name: String,
    pub new_mcp_cmd: String,
    pub new_mcp_args: String,
    pub new_mcp_url: String,

    // Theme & custom/animated background
    pub background_engine: BackgroundEngine,
    last_applied_luma_bucket: Option<i32>,
    pub system_prefers_light: bool,
    pub applied_theme: Option<ThemeMode>,
}

struct LoadedCustomizations {
    skills: Vec<SkillInfo>,
    rules: Vec<RuleInfo>,
    plugins: Vec<PluginInfo>,
    custom_agents: Vec<CustomAgentDef>,
    hooks: HooksMap,
    mcp_config: McpConfigFile,
    mcp_config_raw: String,
}

impl OrbitApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let default_ws = std::env::current_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| ".".to_string());

        let state = load_state(default_ws);
        let current_dir = PathBuf::from(&state.workspace);
        let dir_entries = read_dir_entries(&current_dir);
        let system_prefers_light = if state.theme == ThemeMode::System {
            detect_system_light_theme(&cc.egui_ctx)
        } else {
            false
        };

        // Load skills/rules/plugins/agents/hooks/MCP in background so the window opens instantly
        let (cust_tx, cust_rx) = mpsc::channel();
        let bg_ws = state.workspace.clone();
        let bg_roots = state.skill_roots.clone();
        let bg_plug_en = state.plugin_enabled.clone();
        thread::spawn(move || {
            let skills = load_skills_with_precedence(&bg_ws, &bg_roots);
            let rules = load_rules(&bg_ws);
            let plugins = load_plugins(&bg_ws, &bg_plug_en);
            let custom_agents = load_custom_agents(&bg_ws);
            let hooks = load_hooks(&bg_ws);
            let (mcp_config, mcp_config_raw) = load_mcp_config();
            let _ = cust_tx.send(LoadedCustomizations {
                skills,
                rules,
                plugins,
                custom_agents,
                hooks,
                mcp_config,
                mcp_config_raw,
            });
        });

        let subagents = SubagentManager::new();
        if let Some(active_sess) = state
            .sessions
            .iter()
            .find(|s| s.id == state.active_session_id)
        {
            subagents.load_records(active_sess.subagents.clone());
        }

        let (scheduler_tx, scheduler_rx) = mpsc::channel();
        let update_rx = if state.auto_check_updates {
            let (u_tx, u_rx) = mpsc::channel();
            thread::spawn(move || {
                let _ = u_tx.send(crate::updater::check_and_stage_update_background());
            });
            Some(u_rx)
        } else {
            None
        };

        let mut app = Self {
            state,
            skills: Vec::new(),
            rules: Vec::new(),
            plugins: Vec::new(),
            custom_agents: Vec::new(),
            hooks: HooksMap::new(),
            mcp_config: McpConfigFile::default(),
            mcp_config_raw: "{\n  \"mcpServers\": {}\n}\n".to_string(),
            mcp_statuses: Vec::new(),
            active_view: MainView::Chat,
            aux_tab: AuxTab::Editor,
            plugins_tab: PluginsTab::Plugins,
            show_aux_panel: false,
            show_model_menu: false,
            show_permissions_menu: false,
            show_usage_window: false,
            show_command_palette: false,
            palette_query: String::new(),
            palette_selected: 0,
            status_text: "Listo".to_string(),
            toast_message: None,
            is_busy: false,
            busy_started_at: None,
            event_rx: None,
            pending_approval: None,
            pending_question: None,
            question_selected: Vec::new(),
            question_custom_input: String::new(),
            streaming_msg_idx: None,
            tasks: TaskManager::new(),
            subagents,
            terminal: TerminalState::default(),
            prompt_input: String::new(),
            pending_attachments: Vec::new(),
            scroll_to_bottom: false,
            history_search: String::new(),
            renaming_session_id: None,
            rename_buffer: String::new(),
            current_dir,
            dir_entries,
            open_file_path: None,
            editor_original: String::new(),
            editor_buffer: String::new(),
            selected_artifact_idx: None,
            new_project_name: String::new(),
            new_project_path: String::new(),
            migration_summary: None,
            new_skill_name: String::new(),
            new_skill_desc: String::new(),
            new_skill_body: String::new(),
            new_task_name: String::new(),
            new_task_prompt: String::new(),
            new_task_kind: ScheduleKind::Cron,
            new_task_cron: "0 9 * * 1-5".to_string(),
            new_task_delay_mins: 15,
            new_task_tz: "America/Bogota".to_string(),
            last_scheduler_tick: Instant::now(),
            fetched_models: Vec::new(),
            model_fetch_status: None,
            model_fetch_rx: None,
            scheduler_tx,
            scheduler_rx,
            scheduler_pending: 0,
            mcp_discover_rx: None,
            customizations_rx: Some(cust_rx),
            update_rx,
            settings_section: SettingsSection::General,
            settings_search: String::new(),
            show_mcp_json_editor: false,
            show_mcp_add_form: false,
            new_mcp_name: String::new(),
            new_mcp_cmd: String::new(),
            new_mcp_args: String::new(),
            new_mcp_url: String::new(),
            background_engine: BackgroundEngine::new(),
            last_applied_luma_bucket: None,
            system_prefers_light,
            applied_theme: None,
        };
        app.ensure_theme(&cc.egui_ctx);
        app
    }

    pub fn palette(&self) -> Palette {
        let base = Palette::for_mode(self.state.theme, self.system_prefers_light);
        let eff_luma = self
            .background_engine
            .effective_luminance(&self.state.background, base.is_light);
        base.adapt_for_background(&self.state.background, eff_luma)
    }

    fn ensure_theme(&mut self, ctx: &egui::Context) {
        if self.state.theme == ThemeMode::System && self.applied_theme != Some(ThemeMode::System) {
            self.system_prefers_light = detect_system_light_theme(ctx);
        }
        let eff_luma = self
            .background_engine
            .effective_luminance(&self.state.background, self.system_prefers_light);
        let bucket = eff_luma.map(|l| (l * 100.0).round() as i32);
        if self.applied_theme == Some(self.state.theme) && self.last_applied_luma_bucket == bucket {
            return;
        }
        self.applied_theme = Some(self.state.theme);
        self.last_applied_luma_bucket = bucket;
        self.palette().apply(ctx);
    }

    pub fn effective_security(&self) -> EffectiveSecurity {
        let overrides = self.state.active_project().map(|p| &p.overrides);
        EffectiveSecurity::resolve(&self.state.security, overrides)
    }

    pub fn active_session(&self) -> &Session {
        self.state
            .sessions
            .iter()
            .find(|s| s.id == self.state.active_session_id)
            .unwrap_or(&self.state.sessions[0])
    }

    pub fn active_session_mut(&mut self) -> &mut Session {
        let active_id = self.state.active_session_id.clone();
        if let Some(idx) = self.state.sessions.iter().position(|s| s.id == active_id) {
            return &mut self.state.sessions[idx];
        }
        if self.state.sessions.is_empty() {
            let s = Session::new(&self.state.workspace);
            self.state.active_session_id = s.id.clone();
            self.state.sessions.push(s);
        } else {
            self.state.active_session_id = self.state.sessions[0].id.clone();
        }
        &mut self.state.sessions[0]
    }

    pub fn persist(&self) {
        let _ = save_state(&self.state);
    }

    pub fn new_conversation(&mut self) {
        let mut s = Session::new(&self.state.workspace);
        s.project_id = self.state.active_project_id.clone();
        self.state.active_session_id = s.id.clone();
        self.state.sessions.insert(0, s);
        self.selected_artifact_idx = None;
        self.active_view = MainView::Chat;
        self.persist();
    }

    pub fn switch_session(&mut self, id: &str) {
        self.state.active_session_id = id.to_string();
        self.selected_artifact_idx = None;
        self.streaming_msg_idx = None;
        let subs = self.active_session().subagents.clone();
        self.subagents.load_records(subs);
        self.persist();
    }

    pub fn delete_session(&mut self, id: &str) {
        self.state.sessions.retain(|s| s.id != id);
        if self.state.active_session_id == id && !self.state.sessions.is_empty() {
            self.state.active_session_id = self.state.sessions[0].id.clone();
        }
        self.persist();
    }

    pub fn refresh_dir(&mut self) {
        self.dir_entries = read_dir_entries(&self.current_dir);
    }

    pub fn refresh_customizations(&mut self) {
        self.skills = load_skills_with_precedence(&self.state.workspace, &self.state.skill_roots);
        self.rules = load_rules(&self.state.workspace);
        self.plugins = load_plugins(&self.state.workspace, &self.state.plugin_enabled);
        self.custom_agents = load_custom_agents(&self.state.workspace);
        self.hooks = load_hooks(&self.state.workspace);
        let (cfg, raw) = load_mcp_config();
        self.mcp_config = cfg;
        self.mcp_config_raw = raw;
    }

    pub fn open_file(&mut self, path: PathBuf) {
        if let Ok(content) = fs::read_to_string(&path) {
            self.editor_original = content.clone();
            self.editor_buffer = content;
            self.open_file_path = Some(path);
            self.selected_artifact_idx = None;
            self.aux_tab = AuxTab::Editor;
            self.show_aux_panel = true;
        }
    }

    pub fn save_open_file(&mut self) {
        let Some(path) = self.open_file_path.clone() else {
            return;
        };
        if let Err(e) = fs::write(&path, &self.editor_buffer) {
            self.status_text = format!("Error guardando: {e}");
            return;
        }
        let label = path.display().to_string();
        let (diff, added, removed) = unified_diff_stats(&self.editor_original, &self.editor_buffer, &label);
        self.editor_original = self.editor_buffer.clone();
        let sid = self.state.active_session_id.clone();
        let art = create_artifact(
            &sid,
            format!("Guardado: {}", path.file_name().unwrap_or_default().to_string_lossy()),
            "diff",
            Some(label.clone()),
            self.editor_buffer.clone(),
            Some(diff.clone()),
        );
        let s = self.active_session_mut();
        s.artifacts.push(art);
        s.modified_files.push(ModifiedFileEntry {
            path: label,
            added_lines: added,
            removed_lines: removed,
            diff,
            timestamp: Utc::now(),
        });
        self.selected_artifact_idx = Some(s.artifacts.len() - 1);
        self.status_text = "Archivo guardado con diff".to_string();
        self.persist();
    }

    pub fn current_model_display_name(&self) -> String {
        catalog_models()
            .iter()
            .find(|m| m.id == self.state.provider.model)
            .map(|m| m.display_name.to_string())
            .unwrap_or_else(|| self.state.provider.model.clone())
    }

    pub fn resolve_approval(&mut self, decision: ApprovalDecision) {
        if let Some(req) = self.pending_approval.take() {
            if matches!(decision, ApprovalDecision::AllowAlwaysInProject) {
                let grant = PermissionGrant {
                    tool: req.tool_name.clone(),
                    pattern: "*".to_string(),
                    allow: true,
                };
                if let Some(proj) = self.state.active_project_mut() {
                    proj.overrides.permission_grants.push(grant);
                } else {
                    self.state.security.permission_grants.push(grant);
                }
                self.persist();
            }
            let _ = req.reply_tx.send(decision);
        }
    }

    pub fn send_prompt(&mut self) {
        let raw_input = self.prompt_input.trim().to_string();
        if raw_input.is_empty() || self.is_busy {
            return;
        }
        self.prompt_input.clear();
        let attachments = std::mem::take(&mut self.pending_attachments);

        let history = {
            let s = self.active_session_mut();
            let prev_history = s.messages.clone();
            let first = !s.messages.iter().any(|m| m.role == Role::User);
            s.messages.push(ChatMessage::with_attachments(
                Role::User,
                &raw_input,
                attachments.clone(),
            ));
            if first {
                s.title = raw_input.chars().take(42).collect();
            }
            s.updated_at = Utc::now();
            prev_history
        };

        let term_summary = if self.terminal.history.is_empty() {
            None
        } else {
            Some(self.terminal.summary_for_mention())
        };
        let mention_ctx = resolve_mentions_context(
            &raw_input,
            &self.state.workspace,
            term_summary.as_deref(),
        );
        let expanded_input = format!("{}{}", expand_slash_prompt(&raw_input), mention_ctx);

        let skills_prompt = build_active_skills_prompt(&self.skills);
        let rules_prompt = build_active_rules_prompt(&self.rules);
        let system_prompt = format!(
            "You are Orbit, a fast native Rust agentic coding assistant. \
             Workspace: {}. Prefer native tools (create_dir, list_dir, read_file, write_file, replace_file_content, search_text) \
             instead of run_command for file and folder operations. Reply concisely in the user's language.{rules_prompt}{skills_prompt}",
            self.state.workspace
        );

        let mcp_tools = self
            .mcp_statuses
            .iter()
            .filter(|s| *self.state.mcp_enabled.get(&s.name).unwrap_or(&true))
            .flat_map(|s| s.tools.clone())
            .collect::<Vec<_>>();

        let (tx, rx) = mpsc::channel();
        self.event_rx = Some(rx);
        self.is_busy = true;
        self.busy_started_at = Some(Instant::now());
        self.scroll_to_bottom = true;
        self.status_text = "Pensando...".to_string();

        let params = AgentTurnParams {
            session_id: self.state.active_session_id.clone(),
            config: self.state.provider.clone(),
            security: self.effective_security(),
            workspace: self.state.workspace.clone(),
            system_prompt,
            history,
            user_input: expanded_input,
            attachments,
            hooks: self.hooks.clone(),
            tasks: self.tasks.clone(),
            subagents: self.subagents.clone(),
            mcp_cfg: self.mcp_config.clone(),
            mcp_tools,
            tx,
        };

        thread::spawn(move || {
            run_agent_turn(params);
        });
        self.persist();
    }

    pub fn fire_scheduled_task(&mut self, task_id: &str) {
        let Some((prompt, kind)) = self
            .state
            .scheduled_tasks
            .iter()
            .find(|t| t.id == task_id)
            .map(|t| (t.prompt.clone(), t.kind))
        else {
            return;
        };

        if let Some(t) = self.state.scheduled_tasks.iter_mut().find(|t| t.id == task_id) {
            t.last_run = Some(Utc::now());
            t.run_count += 1;
            t.last_result = "Ejecutando en segundo plano...".to_string();
            if kind == ScheduleKind::OneOff {
                t.state = ScheduledTaskState::Completed;
            }
        }
        let cfg = self.state.provider.clone();
        let id_owned = task_id.to_string();
        let tx = self.scheduler_tx.clone();
        self.scheduler_pending += 1;
        thread::spawn(move || {
            let res = single_shot_text(&cfg, "You are Orbit executing a scheduled task.", &prompt);
            let _ = tx.send((id_owned, res));
        });
        self.persist();
    }

    fn poll_scheduler_results(&mut self) {
        let mut results = Vec::new();
        while let Ok(item) = self.scheduler_rx.try_recv() {
            results.push(item);
        }
        if results.is_empty() {
            return;
        }
        let mut changed = false;
        for (task_id, res) in results {
            self.scheduler_pending = self.scheduler_pending.saturating_sub(1);
            if let Some(t) = self.state.scheduled_tasks.iter_mut().find(|t| t.id == task_id) {
                changed = true;
                match res {
                    Ok(txt) => {
                        let short: String = txt.chars().take(180).collect();
                        t.last_result = short.clone();
                        t.logs.push(format!("[{}] OK: {short}", Utc::now().format("%H:%M")));
                        if self.state.notifications_enabled {
                            self.toast_message = Some((
                                format!("Tarea '{}' completada", t.name),
                                Instant::now() + Duration::from_secs(4),
                            ));
                        }
                    }
                    Err(e) => {
                        t.state = ScheduledTaskState::Error;
                        t.last_result = e.clone();
                        t.logs.push(format!("[{}] ERR: {e}", Utc::now().format("%H:%M")));
                    }
                }
            }
        }
        if changed {
            self.persist();
        }
    }

    fn tick_scheduler(&mut self) {
        if self.last_scheduler_tick.elapsed() < Duration::from_secs(15) {
            return;
        }
        self.last_scheduler_tick = Instant::now();
        let now = Utc::now();
        let due_ids: Vec<String> = self
            .state
            .scheduled_tasks
            .iter()
            .filter(|t| is_task_due(t, now))
            .map(|t| t.id.clone())
            .collect();
        for id in due_ids {
            self.fire_scheduled_task(&id);
        }
    }

    fn poll_agent_events(&mut self) {
        let mut finished = false;
        let mut events = Vec::new();
        if let Some(rx) = &self.event_rx {
            while let Ok(ev) = rx.try_recv() {
                events.push(ev);
            }
        }
        for ev in events {
            match ev {
                AgentEvent::Status(s) => self.status_text = s,
                AgentEvent::StreamStart => {
                    let s = self.active_session_mut();
                    let mut msg = ChatMessage::new(Role::Assistant, "");
                    msg.is_streaming = true;
                    s.messages.push(msg);
                    self.streaming_msg_idx = Some(s.messages.len() - 1);
                    self.scroll_to_bottom = true;
                }
                AgentEvent::StreamDelta(delta) => {
                    if let Some(idx) = self.streaming_msg_idx {
                        let s = self.active_session_mut();
                        if let Some(msg) = s.messages.get_mut(idx) {
                            msg.content.push_str(&delta);
                        }
                    }
                    self.scroll_to_bottom = true;
                }
                AgentEvent::StreamEnd => {
                    if let Some(idx) = self.streaming_msg_idx.take() {
                        if let Some(msg) = self.active_session_mut().messages.get_mut(idx) {
                            msg.is_streaming = false;
                        }
                    }
                }
                AgentEvent::StepUpdate(steps) => {
                    self.active_session_mut().steps = steps;
                }
                AgentEvent::MetricsUpdate(m) => {
                    self.active_session_mut().metrics = m;
                }
                AgentEvent::ApprovalRequired(req) => {
                    self.pending_approval = Some(req);
                }
                AgentEvent::QuestionRequired(req) => {
                    self.pending_question = Some(req);
                }
                AgentEvent::ToolExecuted(rec) => {
                    let refresh = rec.name == "create_dir" || rec.name == "write_file";
                    self.active_session_mut().tool_log.push(rec);
                    if refresh {
                        self.refresh_dir();
                    }
                }
                AgentEvent::ArtifactCreated(art) => {
                    let s = self.active_session_mut();
                    s.artifacts.push(art);
                    self.selected_artifact_idx = Some(s.artifacts.len() - 1);
                    self.refresh_dir();
                }
                AgentEvent::ModifiedFile(mf) => {
                    self.active_session_mut().modified_files.push(mf);
                }
                AgentEvent::SubagentUpdated(rec) => {
                    let s = self.active_session_mut();
                    if let Some(existing) = s.subagents.iter_mut().find(|r| r.id == rec.id) {
                        *existing = rec;
                    } else {
                        s.subagents.insert(0, rec);
                    }
                }
                AgentEvent::MessageAdded(msg) => {
                    let s = self.active_session_mut();
                    s.messages.push(msg);
                    s.updated_at = Utc::now();
                    self.scroll_to_bottom = true;
                }
                AgentEvent::Notification(note) => {
                    if self.state.notifications_enabled {
                        self.toast_message = Some((note, Instant::now() + Duration::from_secs(4)));
                    }
                }
                AgentEvent::Finished(res) => {
                    finished = true;
                    self.pending_approval = None;
                    self.streaming_msg_idx = None;
                    let total_secs = self
                        .busy_started_at
                        .take()
                        .map(|t| t.elapsed().as_secs_f32())
                        .unwrap_or(0.0);
                    match res {
                        Ok(()) => {
                            self.status_text = format!("Listo ({total_secs:.1}s)");
                            if self.state.notifications_enabled {
                                self.toast_message = Some((
                                    format!("Orbit terminó en {total_secs:.1}s"),
                                    Instant::now() + Duration::from_secs(3),
                                ));
                            }
                        }
                        Err(e) => {
                            self.status_text = format!("Error ({total_secs:.1}s)");
                            self.active_session_mut()
                                .messages
                                .push(ChatMessage::new(Role::Assistant, format!("Error: {e}")));
                            self.scroll_to_bottom = true;
                        }
                    }
                    let sec = self.effective_security();
                    crate::customizations::hooks::spawn_lifecycle_hooks(
                        self.hooks.clone(),
                        crate::customizations::hooks::LifecycleHookEvent::Stop,
                        self.state.workspace.clone(),
                        sec,
                    );
                    self.persist();
                }
            }
        }
        if finished {
            self.is_busy = false;
            self.event_rx = None;
        }
    }

    pub fn trigger_model_fetch(&mut self) {
        if self.model_fetch_rx.is_some() {
            return;
        }
        let cfg = self.state.provider.clone();
        let (tx, rx) = mpsc::channel();
        self.model_fetch_rx = Some(rx);
        self.model_fetch_status = Some("Actualizando...".to_string());
        thread::spawn(move || {
            let _ = tx.send(fetch_available_models(&cfg));
        });
    }

    fn poll_model_fetch(&mut self) {
        if let Some(res) = self.model_fetch_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.model_fetch_rx = None;
            match res {
                Ok(models) => {
                    self.model_fetch_status = Some(format!("{} modelos", models.len()));
                    self.fetched_models = models;
                }
                Err(e) => self.model_fetch_status = Some(e),
            }
        }
    }

    pub fn trigger_mcp_discovery(&mut self) {
        if self.mcp_discover_rx.is_some() {
            return;
        }
        let servers: Vec<(String, _)> = self
            .mcp_config
            .mcp_servers
            .iter()
            .filter(|(name, _)| *self.state.mcp_enabled.get(*name).unwrap_or(&true))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let (tx, rx) = mpsc::channel();
        self.mcp_discover_rx = Some(rx);
        self.status_text = "Reconectando servidores MCP activos...".to_string();
        thread::spawn(move || {
            let mut statuses = Vec::new();
            for (name, cfg) in &servers {
                statuses.push(discover_server(name, cfg));
            }
            let _ = tx.send((true, statuses));
        });
    }

    pub fn reset_single_mcp(&mut self, name: String) {
        if self.mcp_discover_rx.is_some() {
            return;
        }
        let Some(cfg) = self.mcp_config.mcp_servers.get(&name).cloned() else {
            return;
        };
        self.mcp_statuses.retain(|s| s.name != name);
        let (tx, rx) = mpsc::channel();
        self.mcp_discover_rx = Some(rx);
        self.status_text = format!("Reseteando MCP '{name}'...");
        thread::spawn(move || {
            let st = discover_server(&name, &cfg);
            let _ = tx.send((false, vec![st]));
        });
    }

    fn poll_mcp_discovery(&mut self) {
        if let Some((replace_all, statuses)) =
            self.mcp_discover_rx.as_ref().and_then(|rx| rx.try_recv().ok())
        {
            self.mcp_discover_rx = None;
            if replace_all {
                self.mcp_statuses = statuses;
            } else {
                for st in statuses {
                    self.mcp_statuses.retain(|e| e.name != st.name);
                    self.mcp_statuses.push(st);
                }
            }
            let connected = self.mcp_statuses.iter().filter(|s| s.connected).count();
            let total_tools: usize = self.mcp_statuses.iter().map(|s| s.tools.len()).sum();
            self.status_text = format!(
                "MCP listo ({connected} conectados, {total_tools} herramientas)"
            );
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_model_menu = false;
            self.show_permissions_menu = false;
            self.show_command_palette = false;
        }
        if ctx.input(|i| i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::K)) {
            self.show_command_palette = !self.show_command_palette;
            if self.show_command_palette {
                self.palette_selected = 0;
            }
        }
        let sc = self.state.shortcuts.clone();
        if let Some(k) = parse_key_name(&sc.new_chat_key) {
            if ctx.input(|i| i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(k)) {
                self.new_conversation();
            }
        }
        if let Some(k) = parse_key_name(&sc.toggle_panel_key) {
            if ctx.input(|i| i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(k)) {
                self.show_aux_panel = !self.show_aux_panel;
            }
        }
        if let Some(k) = parse_key_name(&sc.open_settings_key) {
            if ctx.input(|i| i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(k)) {
                self.active_view = MainView::Settings;
            }
        }
        if let Some(k) = parse_key_name(&sc.open_plugins_key) {
            if ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(k)) {
                self.active_view = MainView::Plugins;
            }
        }
    }

    fn handle_background_drop(&mut self, ctx: &egui::Context) {
        if !(self.active_view == MainView::Settings
            && self.settings_section == SettingsSection::Appearance)
        {
            return;
        }
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for df in dropped {
            if let Some(path) = df.path {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if matches!(
                    ext.as_str(),
                    "png" | "jpg" | "jpeg" | "gif" | "mp4" | "webm" | "mov" | "mkv"
                ) {
                    self.state.background.path = path.display().to_string();
                    self.state.background.kind = crate::types::BackgroundKind::CustomImage;
                    self.background_engine.force_reload();
                    self.applied_theme = None;
                    self.status_text = "Fondo personalizado aplicado".to_string();
                    self.persist();
                    break;
                }
            }
        }
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        let p = self.palette();
        egui::TopBottomPanel::top("orbit_top_bar")
            .exact_height(44.0)
            .frame(
                egui::Frame::none()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(egui::Margin::symmetric(12.0, 6.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let r = paint_icon_box(ui, 24.0);
                    let t = ctx.input(|i| i.time as f32);
                    draw_black_hole_icon(ui.painter(), r, t);
                    ui.label(RichText::new("Orbit").strong().size(15.5).color(p.text_primary));
                    ui.separator();
                    ui.label(RichText::new(&self.state.workspace).size(11.5).color(p.text_muted));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let panel_lbl = if self.show_aux_panel { "Ocultar panel" } else { "Panel" };
                        if ui.selectable_label(self.show_aux_panel, panel_lbl).clicked() {
                            self.show_aux_panel = !self.show_aux_panel;
                        }
                        if ui.small_button("Recargar").clicked() {
                            self.refresh_dir();
                            self.refresh_customizations();
                        }
                        ui.separator();
                        let col = if self.is_busy { p.amber } else { p.text_muted };
                        ui.label(RichText::new(&self.status_text).size(12.0).color(col));
                        if let Some((msg, until)) = &self.toast_message {
                            if Instant::now() < *until {
                                ui.label(RichText::new(format!("· {msg}")).size(11.5).color(p.green));
                            }
                        }
                    });
                });
            });
    }
}

impl eframe::App for OrbitApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_background_drop(ctx);
        let base_canvas = Palette::for_mode(self.state.theme, self.system_prefers_light).bg_canvas;
        self.background_engine
            .paint(ctx, &self.state.background, base_canvas);
        self.ensure_theme(ctx);
        self.handle_shortcuts(ctx);
        self.poll_agent_events();
        self.poll_model_fetch();
        self.poll_scheduler_results();
        self.poll_mcp_discovery();
        if let Some(loaded) = self.customizations_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.customizations_rx = None;
            self.skills = loaded.skills;
            self.rules = loaded.rules;
            self.plugins = loaded.plugins;
            self.custom_agents = loaded.custom_agents;
            self.hooks = loaded.hooks;
            self.mcp_config = loaded.mcp_config;
            self.mcp_config_raw = loaded.mcp_config_raw;
        }
        if let Some(msg_opt) = self.update_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.update_rx = None;
            if let Some(msg) = msg_opt {
                self.toast_message = Some((msg, Instant::now() + Duration::from_secs(8)));
            }
        }
        self.tick_scheduler();

        if self.is_busy
            || self.model_fetch_rx.is_some()
            || self.scheduler_pending > 0
            || self.mcp_discover_rx.is_some()
            || self.customizations_rx.is_some()
        {
            ctx.request_repaint();
        } else if self.show_model_menu && !self.state.reduced_motion {
            // Smooth 60fps for PRISM-118 orb/waveform & particle slider animations
            ctx.request_repaint_after(Duration::from_millis(16));
        } else if self.state.reduced_motion {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            // Smooth ~30fps animation for the colorful black hole logo icon
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        render_top_bar_wrapper(self, ctx);
        render_sidebar(self, ctx);
        render_aux_pane(self, ctx);

        match self.active_view {
            MainView::Chat => render_chat_view(self, ctx),
            MainView::Projects => {
                let p = self.palette();
                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(p.bg_canvas).inner_margin(20.0))
                    .show(ctx, |ui| render_projects_view(self, ui));
            }
            MainView::Scheduler => {
                let p = self.palette();
                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(p.bg_canvas).inner_margin(20.0))
                    .show(ctx, |ui| render_scheduler_view(self, ui));
            }
            MainView::Plugins => {
                let p = self.palette();
                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(p.bg_canvas).inner_margin(20.0))
                    .show(ctx, |ui| render_plugins_view(self, ui));
            }
            MainView::Settings => {
                let p = self.palette();
                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(p.bg_canvas).inner_margin(16.0))
                    .show(ctx, |ui| render_settings_view(self, ui));
            }
        }

        render_model_menu(self, ctx);
        render_permissions_menu(self, ctx);
        render_usage_window(self, ctx);
        render_question_modal(self, ctx);
        modals::render_command_palette(self, ctx);
    }
}

fn render_top_bar_wrapper(app: &mut OrbitApp, ctx: &egui::Context) {
    app.render_top_bar(ctx);
}

fn read_dir_entries(dir: &Path) -> Vec<(String, PathBuf, bool)> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" || name == "target" {
            continue;
        }
        out.push((name, path.clone(), path.is_dir()));
    }
    out.sort_by(|a, b| match (a.2, b.2) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.0.to_lowercase().cmp(&b.0.to_lowercase()),
    });
    out
}

pub fn parse_key_name(raw: &str) -> Option<egui::Key> {
    let key = raw.trim().to_ascii_uppercase();
    match key.as_str() {
        "A" => Some(egui::Key::A),
        "B" => Some(egui::Key::B),
        "C" => Some(egui::Key::C),
        "D" => Some(egui::Key::D),
        "E" => Some(egui::Key::E),
        "F" => Some(egui::Key::F),
        "G" => Some(egui::Key::G),
        "H" => Some(egui::Key::H),
        "I" => Some(egui::Key::I),
        "J" => Some(egui::Key::J),
        "K" => Some(egui::Key::K),
        "L" => Some(egui::Key::L),
        "M" => Some(egui::Key::M),
        "N" => Some(egui::Key::N),
        "O" => Some(egui::Key::O),
        "P" => Some(egui::Key::P),
        "Q" => Some(egui::Key::Q),
        "R" => Some(egui::Key::R),
        "S" => Some(egui::Key::S),
        "T" => Some(egui::Key::T),
        "U" => Some(egui::Key::U),
        "V" => Some(egui::Key::V),
        "W" => Some(egui::Key::W),
        "X" => Some(egui::Key::X),
        "Y" => Some(egui::Key::Y),
        "Z" => Some(egui::Key::Z),
        "," | "COMMA" => Some(egui::Key::Comma),
        "." | "PERIOD" => Some(egui::Key::Period),
        "/" | "SLASH" => Some(egui::Key::Slash),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_configurable_shortcut_keys() {
        assert_eq!(parse_key_name("n"), Some(egui::Key::N));
        assert_eq!(parse_key_name("B"), Some(egui::Key::B));
        assert_eq!(parse_key_name(","), Some(egui::Key::Comma));
        assert_eq!(parse_key_name(" p "), Some(egui::Key::P));
        assert_eq!(parse_key_name(""), None);
    }
}
