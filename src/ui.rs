use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use chrono::Utc;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};
use uuid::Uuid;

use crate::icons::{
    draw_bolt_icon, draw_check_icon, draw_chevron_down, draw_claude_starburst, draw_context_ring,
    draw_gemini_sparkle, draw_model_ring, draw_shield_icon, paint_icon_box,
};
use crate::provider::{fetch_available_models, run_agent_turn};
use crate::skills::{build_active_skills_prompt, load_skills};
use crate::store::{load_state, save_state};
use crate::tools::{run_shell_command, unified_diff};
use crate::types::{
    catalog_models, AgentEvent, AppStateData, ApprovalRequest, Artifact, ChatMessage,
    PermissionMode, ProviderKind, Role, Session, SkillInfo, StepStatus, ThemeMode, ThinkingLevel,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeftTab {
    Sessions,
    Files,
    Skills,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RightTab {
    Editor,
    Terminal,
    Tools,
}

#[derive(Clone, Copy)]
struct Palette {
    is_light: bool,
    bg_canvas: Color32,
    bg_sidebar: Color32,
    bg_surface: Color32,
    bg_elevated: Color32,
    bg_user_msg: Color32,
    border: Color32,
    border_active: Color32,
    text_primary: Color32,
    text_muted: Color32,
    accent: Color32,
    green: Color32,
    green_bg: Color32,
    green_border: Color32,
    red: Color32,
    amber: Color32,
}

pub struct OrbitApp {
    state: AppStateData,
    skills: Vec<SkillInfo>,
    left_tab: LeftTab,
    right_tab: RightTab,
    show_aux_panel: bool,
    show_settings: bool,
    status_text: String,
    is_busy: bool,
    event_rx: Option<Receiver<AgentEvent>>,
    pending_approval: Option<ApprovalRequest>,

    // Chat input
    prompt_input: String,

    // File explorer / editor
    current_dir: PathBuf,
    dir_entries: Vec<(String, PathBuf, bool)>,
    open_file_path: Option<PathBuf>,
    editor_original: String,
    editor_buffer: String,
    selected_artifact_idx: Option<usize>,

    // Terminal
    terminal_input: String,
    terminal_log: Vec<(String, bool, String)>,

    // Skills filter
    skill_filter: String,
    preview_skill_idx: Option<usize>,

    // Popovers below main bar
    show_model_menu: bool,
    show_permissions_menu: bool,
    show_usage_window: bool,
    scroll_to_bottom: bool,
    fetched_models: Vec<String>,
    model_fetch_status: Option<String>,
    model_fetch_rx: Option<Receiver<Result<Vec<String>, String>>>,
    system_prefers_light: bool,
    applied_theme: Option<ThemeMode>,
}

impl OrbitApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let default_ws = std::env::current_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "/home/antigravity".to_string());

        let state = load_state(default_ws);
        let skills = load_skills(&state.skill_roots);
        let current_dir = PathBuf::from(&state.workspace);
        let dir_entries = read_dir_entries(&current_dir);
        let system_prefers_light = detect_system_light_theme(&cc.egui_ctx);

        let mut app = Self {
            state,
            skills,
            left_tab: LeftTab::Sessions,
            right_tab: RightTab::Editor,
            show_aux_panel: false,
            show_settings: false,
            status_text: "Listo".to_string(),
            is_busy: false,
            event_rx: None,
            pending_approval: None,
            prompt_input: String::new(),
            current_dir,
            dir_entries,
            open_file_path: None,
            editor_original: String::new(),
            editor_buffer: String::new(),
            selected_artifact_idx: None,
            terminal_input: String::new(),
            terminal_log: Vec::new(),
            skill_filter: String::new(),
            preview_skill_idx: None,
            show_model_menu: false,
            show_permissions_menu: false,
            show_usage_window: false,
            scroll_to_bottom: false,
            fetched_models: Vec::new(),
            model_fetch_status: None,
            model_fetch_rx: None,
            system_prefers_light,
            applied_theme: None,
        };
        app.ensure_theme(&cc.egui_ctx);
        app
    }

    fn palette(&self) -> Palette {
        let effective = match self.state.theme {
            ThemeMode::System => {
                if self.system_prefers_light {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
                }
            }
            other => other,
        };

        match effective {
            ThemeMode::Light => Palette {
                is_light: true,
                bg_canvas: Color32::from_rgb(248, 249, 252),
                bg_sidebar: Color32::from_rgb(240, 242, 247),
                bg_surface: Color32::from_rgb(255, 255, 255),
                bg_elevated: Color32::from_rgb(244, 246, 250),
                bg_user_msg: Color32::from_rgb(228, 237, 250),
                border: Color32::from_rgb(214, 219, 230),
                border_active: Color32::from_rgb(56, 130, 210),
                text_primary: Color32::from_rgb(24, 28, 36),
                text_muted: Color32::from_rgb(104, 112, 128),
                accent: Color32::from_rgb(38, 125, 215),
                green: Color32::from_rgb(22, 148, 80),
                green_bg: Color32::from_rgb(226, 246, 235),
                green_border: Color32::from_rgb(52, 168, 102),
                red: Color32::from_rgb(205, 58, 58),
                amber: Color32::from_rgb(195, 130, 22),
            },
            ThemeMode::Classic => Palette {
                is_light: false,
                bg_canvas: Color32::from_rgb(17, 20, 26),
                bg_sidebar: Color32::from_rgb(14, 17, 22),
                bg_surface: Color32::from_rgb(22, 26, 34),
                bg_elevated: Color32::from_rgb(28, 33, 44),
                bg_user_msg: Color32::from_rgb(31, 48, 69),
                border: Color32::from_rgb(48, 56, 72),
                border_active: Color32::from_rgb(80, 145, 215),
                text_primary: Color32::from_gray(232),
                text_muted: Color32::from_gray(145),
                accent: Color32::from_rgb(96, 200, 255),
                green: Color32::from_rgb(85, 212, 135),
                green_bg: Color32::from_rgb(18, 48, 34),
                green_border: Color32::from_rgb(54, 156, 94),
                red: Color32::from_rgb(235, 105, 95),
                amber: Color32::from_rgb(245, 195, 90),
            },
            ThemeMode::Dark | ThemeMode::System => Palette {
                is_light: false,
                bg_canvas: Color32::from_rgb(13, 15, 20),
                bg_sidebar: Color32::from_rgb(11, 13, 17),
                bg_surface: Color32::from_rgb(19, 22, 28),
                bg_elevated: Color32::from_rgb(25, 29, 37),
                bg_user_msg: Color32::from_rgb(28, 34, 46),
                border: Color32::from_rgb(40, 46, 58),
                border_active: Color32::from_rgb(76, 155, 225),
                text_primary: Color32::from_rgb(232, 236, 242),
                text_muted: Color32::from_rgb(138, 146, 162),
                accent: Color32::from_rgb(76, 198, 224),
                green: Color32::from_rgb(72, 208, 128),
                green_bg: Color32::from_rgb(15, 44, 30),
                green_border: Color32::from_rgb(48, 150, 90),
                red: Color32::from_rgb(228, 98, 86),
                amber: Color32::from_rgb(242, 190, 86),
            },
        }
    }

    fn ensure_theme(&mut self, ctx: &egui::Context) {
        if self.applied_theme == Some(self.state.theme) {
            return;
        }
        self.applied_theme = Some(self.state.theme);
        if self.state.theme == ThemeMode::System {
            self.system_prefers_light = detect_system_light_theme(ctx);
        }
        let p = self.palette();
        let mut visuals = if p.is_light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.panel_fill = p.bg_canvas;
        visuals.window_fill = p.bg_surface;
        visuals.extreme_bg_color = p.bg_sidebar;
        visuals.widgets.inactive.bg_fill = p.bg_elevated;
        visuals.widgets.hovered.bg_fill = if p.is_light {
            Color32::from_rgb(230, 234, 242)
        } else {
            Color32::from_rgb(36, 42, 54)
        };
        visuals.widgets.noninteractive.fg_stroke.color = p.text_primary;
        visuals.selection.bg_fill = Color32::from_rgb(38, 110, 175);
        ctx.set_visuals(visuals);
    }

    fn active_session_mut(&mut self) -> &mut Session {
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

    fn active_session(&self) -> &Session {
        self.state
            .sessions
            .iter()
            .find(|s| s.id == self.state.active_session_id)
            .unwrap_or(&self.state.sessions[0])
    }

    fn persist(&self) {
        let _ = save_state(&self.state);
    }

    fn refresh_dir(&mut self) {
        self.dir_entries = read_dir_entries(&self.current_dir);
    }

    fn refresh_skills(&mut self) {
        self.skills = load_skills(&self.state.skill_roots);
    }

    fn open_file(&mut self, path: PathBuf) {
        if let Ok(content) = fs::read_to_string(&path) {
            self.editor_original = content.clone();
            self.editor_buffer = content;
            self.open_file_path = Some(path);
            self.selected_artifact_idx = None;
            self.right_tab = RightTab::Editor;
            self.show_aux_panel = true;
        }
    }

    fn save_open_file(&mut self) {
        let Some(path) = self.open_file_path.clone() else {
            return;
        };
        if let Err(e) = fs::write(&path, &self.editor_buffer) {
            self.status_text = format!("Error guardando: {e}");
            return;
        }
        let label = path.display().to_string();
        let diff = unified_diff(&self.editor_original, &self.editor_buffer, &label);
        self.editor_original = self.editor_buffer.clone();
        let art = Artifact {
            id: Uuid::new_v4().to_string(),
            title: format!(
                "Guardado: {}",
                path.file_name().unwrap_or_default().to_string_lossy()
            ),
            path: Some(label),
            content: self.editor_buffer.clone(),
            diff: Some(diff),
            created_at: Utc::now(),
        };
        self.active_session_mut().artifacts.push(art);
        self.selected_artifact_idx = Some(self.active_session().artifacts.len() - 1);
        self.status_text = "Archivo guardado con diff".to_string();
        self.persist();
    }

    fn send_prompt(&mut self) {
        let input = self.prompt_input.trim().to_string();
        if input.is_empty() || self.is_busy {
            return;
        }
        self.prompt_input.clear();

        let history = {
            let s = self.active_session_mut();
            let first = !s.messages.iter().any(|m| m.role == Role::User);
            s.messages.push(ChatMessage::new(Role::User, &input));
            if first {
                let short: String = input.chars().take(42).collect();
                s.title = short;
            }
            s.updated_at = Utc::now();
            s.messages.clone()
        };

        let config = self.state.provider.clone();
        let permissions = self.state.permissions;
        let workspace = self.state.workspace.clone();
        let skills_prompt = build_active_skills_prompt(&self.skills);
        let system_prompt = format!(
            "You are Orbit, a concise, accurate native Rust agentic coding assistant. \
             Workspace: {workspace}. Use tools to inspect and edit files instead of guessing. \
             Reply in the user's language.{skills_prompt}"
        );

        let (tx, rx) = mpsc::channel();
        self.event_rx = Some(rx);
        self.is_busy = true;
        self.scroll_to_bottom = true;
        self.status_text = "Pensando...".to_string();

        thread::spawn(move || {
            run_agent_turn(
                config,
                permissions,
                workspace,
                system_prompt,
                history,
                input,
                tx,
            );
        });
        self.persist();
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
                AgentEvent::StepUpdate(steps) => {
                    self.active_session_mut().steps = steps;
                }
                AgentEvent::MetricsUpdate(m) => {
                    self.active_session_mut().metrics = m;
                }
                AgentEvent::ApprovalRequired(req) => {
                    self.pending_approval = Some(req);
                }
                AgentEvent::ToolExecuted(rec) => {
                    self.active_session_mut().tool_log.push(rec);
                }
                AgentEvent::ArtifactCreated(art) => {
                    let s = self.active_session_mut();
                    s.artifacts.push(art);
                    self.selected_artifact_idx = Some(s.artifacts.len() - 1);
                    self.refresh_dir();
                }
                AgentEvent::MessageAdded(msg) => {
                    let s = self.active_session_mut();
                    s.messages.push(msg);
                    s.updated_at = Utc::now();
                    self.scroll_to_bottom = true;
                }
                AgentEvent::Finished(res) => {
                    finished = true;
                    self.pending_approval = None;
                    match res {
                        Ok(()) => self.status_text = "Listo".to_string(),
                        Err(e) => {
                            self.status_text = "Error".to_string();
                            self.active_session_mut()
                                .messages
                                .push(ChatMessage::new(Role::Assistant, format!("Error: {e}")));
                            self.scroll_to_bottom = true;
                        }
                    }
                    self.persist();
                }
            }
        }
        if finished {
            self.is_busy = false;
            self.event_rx = None;
        }
    }

    fn trigger_model_fetch(&mut self) {
        if self.model_fetch_rx.is_some() {
            return;
        }
        let cfg = self.state.provider.clone();
        let (tx, rx) = mpsc::channel();
        self.model_fetch_rx = Some(rx);
        self.model_fetch_status = Some("Actualizando...".to_string());
        thread::spawn(move || {
            let res = fetch_available_models(&cfg);
            let _ = tx.send(res);
        });
    }

    fn poll_model_fetch(&mut self) {
        let result = self
            .model_fetch_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());
        if let Some(res) = result {
            self.model_fetch_rx = None;
            match res {
                Ok(models) => {
                    let count = models.len();
                    self.fetched_models = models;
                    self.model_fetch_status = Some(format!("{count} modelos"));
                }
                Err(e) => {
                    self.model_fetch_status = Some(e);
                }
            }
        }
    }

    fn current_model_display_name(&self) -> String {
        if let Some(opt) = catalog_models()
            .iter()
            .find(|m| m.id == self.state.provider.model)
        {
            opt.display_name.to_string()
        } else {
            self.state.provider.model.clone()
        }
    }

    fn paint_provider_icon(&self, ui: &mut egui::Ui, provider: ProviderKind, size: f32) {
        let rect = paint_icon_box(ui, size);
        let painter = ui.painter();
        let p = self.palette();
        match provider {
            ProviderKind::Gemini => draw_gemini_sparkle(painter, rect, p.accent),
            ProviderKind::Anthropic => {
                draw_claude_starburst(painter, rect, Color32::from_rgb(232, 138, 102))
            }
            ProviderKind::OpenAiCompatible | ProviderKind::Ollama => {
                draw_model_ring(painter, rect, Color32::from_rgb(168, 185, 220))
            }
        }
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        let p = self.palette();
        egui::TopBottomPanel::top("top_bar")
            .exact_height(44.0)
            .frame(
                egui::Frame::none()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(egui::Margin::symmetric(12.0, 6.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // Clean Orbit brand mark + single word "Orbit"
                    let logo_rect = paint_icon_box(ui, 16.0);
                    ui.painter().circle_stroke(
                        logo_rect.center(),
                        6.0,
                        Stroke::new(1.8_f32, p.accent),
                    );
                    ui.painter()
                        .circle_filled(logo_rect.center(), 2.2, p.accent);
                    ui.label(
                        RichText::new("Orbit")
                            .strong()
                            .size(15.5)
                            .color(p.text_primary),
                    );
                    ui.separator();

                    ui.label(RichText::new("Workspace").size(12.0).color(p.text_muted));
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.state.workspace)
                            .desired_width(240.0),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.current_dir = PathBuf::from(&self.state.workspace);
                        self.refresh_dir();
                        self.persist();
                    }
                    if ui
                        .small_button("Recargar")
                        .on_hover_text("Recargar archivos y skills")
                        .clicked()
                    {
                        self.current_dir = PathBuf::from(&self.state.workspace);
                        self.refresh_dir();
                        self.refresh_skills();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("+ Nueva").clicked() {
                            let s = Session::new(&self.state.workspace);
                            self.state.active_session_id = s.id.clone();
                            self.state.sessions.insert(0, s);
                            self.selected_artifact_idx = None;
                            self.persist();
                        }
                        if ui.button("Ajustes").clicked() {
                            self.show_settings = !self.show_settings;
                        }
                        let panel_label = if self.show_aux_panel {
                            "Ocultar panel"
                        } else {
                            "Panel"
                        };
                        if ui.selectable_label(self.show_aux_panel, panel_label).clicked() {
                            self.show_aux_panel = !self.show_aux_panel;
                        }
                        ui.separator();
                        let status_color = if self.is_busy {
                            p.amber
                        } else {
                            p.text_muted
                        };
                        ui.label(RichText::new(&self.status_text).size(12.0).color(status_color));
                    });
                });
            });
    }

    fn render_left_panel(&mut self, ctx: &egui::Context) {
        let p = self.palette();
        egui::SidePanel::left("left_panel")
            .resizable(true)
            .default_width(230.0)
            .min_width(170.0)
            .frame(
                egui::Frame::none()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(egui::Margin::same(8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.left_tab, LeftTab::Sessions, "Sesiones");
                    ui.selectable_value(&mut self.left_tab, LeftTab::Files, "Archivos");
                    ui.selectable_value(
                        &mut self.left_tab,
                        LeftTab::Skills,
                        format!("Skills ({})", self.skills.len()),
                    );
                });
                ui.separator();

                match self.left_tab {
                    LeftTab::Sessions => self.render_sessions_tab(ui),
                    LeftTab::Files => self.render_files_tab(ui),
                    LeftTab::Skills => self.render_skills_tab(ui),
                }
            });
    }

    fn render_sessions_tab(&mut self, ui: &mut egui::Ui) {
        let active_id = self.state.active_session_id.clone();
        let mut switch_to = None;
        let mut delete_id = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            for s in &self.state.sessions {
                let selected = s.id == active_id;
                ui.horizontal(|ui| {
                    let resp = ui.selectable_label(selected, &s.title);
                    if resp.clicked() {
                        switch_to = Some(s.id.clone());
                    }
                    if self.state.sessions.len() > 1
                        && ui.small_button("x").on_hover_text("Eliminar").clicked()
                    {
                        delete_id = Some(s.id.clone());
                    }
                });
            }
        });

        if let Some(id) = switch_to {
            self.state.active_session_id = id;
            self.selected_artifact_idx = None;
            self.persist();
        }
        if let Some(id) = delete_id {
            self.state.sessions.retain(|s| s.id != id);
            if self.state.active_session_id == id && !self.state.sessions.is_empty() {
                self.state.active_session_id = self.state.sessions[0].id.clone();
            }
            self.persist();
        }
    }

    fn render_files_tab(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        ui.horizontal(|ui| {
            if ui.small_button("..").on_hover_text("Subir carpeta").clicked() {
                if let Some(parent) = self.current_dir.parent() {
                    self.current_dir = parent.to_path_buf();
                    self.refresh_dir();
                }
            }
            ui.label(
                RichText::new(self.current_dir.display().to_string())
                    .size(11.0)
                    .color(p.text_muted),
            );
        });
        ui.add_space(4.0);

        let mut next_dir = None;
        let mut open_path = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (name, path, is_dir) in &self.dir_entries {
                let label = if *is_dir {
                    format!("[dir] {name}")
                } else {
                    format!("  {name}")
                };
                if ui.selectable_label(false, label).clicked() {
                    if *is_dir {
                        next_dir = Some(path.clone());
                    } else {
                        open_path = Some(path.clone());
                    }
                }
            }
        });

        if let Some(d) = next_dir {
            self.current_dir = d;
            self.refresh_dir();
        }
        if let Some(p) = open_path {
            self.open_file(p);
        }
    }

    fn render_skills_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.skill_filter)
                    .hint_text("Filtrar skills...")
                    .desired_width(135.0),
            );
            if ui.small_button("Refrescar").clicked() {
                self.refresh_skills();
            }
        });
        ui.add_space(4.0);

        let filter = self.skill_filter.to_lowercase();
        let mut clicked_preview = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (idx, skill) in self.skills.iter_mut().enumerate() {
                if !filter.is_empty()
                    && !skill.name.to_lowercase().contains(&filter)
                    && !skill.description.to_lowercase().contains(&filter)
                {
                    continue;
                }
                ui.horizontal(|ui| {
                    ui.checkbox(&mut skill.active, "");
                    if ui
                        .selectable_label(self.preview_skill_idx == Some(idx), &skill.name)
                        .clicked()
                    {
                        clicked_preview = Some(idx);
                    }
                });
            }
        });

        if let Some(idx) = clicked_preview {
            self.preview_skill_idx = Some(idx);
            let s = &self.skills[idx];
            self.editor_original = s.body.clone();
            self.editor_buffer = format!("# {}\n{}\n\n{}", s.name, s.description, s.body);
            self.open_file_path = Some(PathBuf::from(&s.path));
            self.selected_artifact_idx = None;
            self.right_tab = RightTab::Editor;
            self.show_aux_panel = true;
        }
    }

    fn render_right_panel(&mut self, ctx: &egui::Context) {
        if !self.show_aux_panel {
            return;
        }
        let p = self.palette();
        let tool_count = self.active_session().tool_log.len();
        egui::SidePanel::right("right_panel")
            .resizable(true)
            .default_width(360.0)
            .min_width(240.0)
            .frame(
                egui::Frame::none()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(egui::Margin::same(8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.right_tab, RightTab::Editor, "Editor / Diff");
                    ui.selectable_value(&mut self.right_tab, RightTab::Terminal, "Terminal");
                    ui.selectable_value(
                        &mut self.right_tab,
                        RightTab::Tools,
                        format!("Herramientas ({tool_count})"),
                    );
                });
                ui.separator();

                match self.right_tab {
                    RightTab::Editor => self.render_editor_tab(ui),
                    RightTab::Terminal => self.render_terminal_tab(ui),
                    RightTab::Tools => self.render_tools_tab(ui),
                }
            });
    }

    fn render_editor_tab(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let art_titles: Vec<String> = self
            .active_session()
            .artifacts
            .iter()
            .map(|a| a.title.clone())
            .collect();
        if !art_titles.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for (i, title) in art_titles.iter().enumerate() {
                    if ui
                        .selectable_label(self.selected_artifact_idx == Some(i), title)
                        .clicked()
                    {
                        self.selected_artifact_idx = Some(i);
                    }
                }
            });
            ui.separator();
        }

        if let Some(idx) = self.selected_artifact_idx {
            if let Some(art) = self.active_session().artifacts.get(idx) {
                let mut close_diff = false;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&art.title).strong());
                    if ui.small_button("Cerrar diff").clicked() {
                        close_diff = true;
                    }
                });
                let diff_text = art.diff.as_deref().unwrap_or(&art.content);
                egui::ScrollArea::both().show(ui, |ui| {
                    for line in diff_text.lines() {
                        let color = if line.starts_with('+') && !line.starts_with("+++") {
                            p.green
                        } else if line.starts_with('-') && !line.starts_with("---") {
                            p.red
                        } else if line.starts_with("@@") {
                            p.accent
                        } else {
                            p.text_primary
                        };
                        ui.label(RichText::new(line).monospace().size(12.0).color(color));
                    }
                });
                if close_diff {
                    self.selected_artifact_idx = None;
                }
                return;
            }
        }

        if let Some(path) = self.open_file_path.clone() {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(path.display().to_string())
                        .size(11.0)
                        .color(p.text_muted),
                );
                if ui.button("Guardar").clicked() {
                    self.save_open_file();
                }
            });
            ui.add_space(4.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_sized(
                    ui.available_size(),
                    egui::TextEdit::multiline(&mut self.editor_buffer)
                        .font(FontId::monospace(12.5))
                        .lock_focus(true),
                );
            });
        } else {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new("Selecciona un archivo o skill\npara verlo/editarlo aquí.")
                        .color(p.text_muted),
                );
            });
        }
    }

    fn render_terminal_tab(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        ui.horizontal(|ui| {
            ui.label(RichText::new("$").monospace().color(p.accent));
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.terminal_input)
                    .hint_text("Comando bash...")
                    .font(FontId::monospace(12.5))
                    .desired_width(ui.available_width() - 75.0),
            );
            let run_now = ui.button("Ejecutar").clicked()
                || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
            if run_now && !self.terminal_input.trim().is_empty() {
                let cmd = self.terminal_input.trim().to_string();
                self.terminal_input.clear();
                let (ok, out) = run_shell_command(&self.state.workspace, &cmd);
                self.terminal_log.push((cmd, ok, out));
                self.refresh_dir();
            }
        });
        ui.separator();

        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for (cmd, ok, out) in &self.terminal_log {
                    let badge = if *ok { "OK" } else { "ERR" };
                    let color = if *ok { p.green } else { p.red };
                    ui.label(
                        RichText::new(format!("[{badge}] $ {cmd}"))
                            .monospace()
                            .strong()
                            .color(color),
                    );
                    ui.label(
                        RichText::new(out)
                            .monospace()
                            .size(11.5)
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                }
            });
    }

    fn render_tools_tab(&self, ui: &mut egui::Ui) {
        let p = self.palette();
        let log = &self.active_session().tool_log;
        if log.is_empty() {
            ui.label(
                RichText::new("Aún no se han ejecutado herramientas en esta sesión.")
                    .color(p.text_muted),
            );
            return;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for rec in log.iter().rev() {
                egui::Frame::none()
                    .fill(p.bg_elevated)
                    .rounding(Rounding::same(6.0))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let color = if rec.ok { p.green } else { p.red };
                            ui.label(RichText::new(&rec.name).strong().color(color));
                            ui.label(
                                RichText::new(rec.timestamp.format("%H:%M:%S").to_string())
                                    .size(10.5)
                                    .color(p.text_muted),
                            );
                        });
                        ui.label(
                            RichText::new(&rec.arguments)
                                .monospace()
                                .size(11.0)
                                .color(p.accent),
                        );
                        ui.label(
                            RichText::new(&rec.output)
                                .monospace()
                                .size(11.0)
                                .color(p.text_primary),
                        );
                    });
                ui.add_space(6.0);
            }
        });
    }

    fn render_composer_panel(&mut self, ctx: &egui::Context) {
        let p = self.palette();

        egui::TopBottomPanel::bottom("composer_panel")
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(p.bg_canvas)
                    .inner_margin(egui::Margin::symmetric(20.0, 12.0)),
            )
            .show(ctx, |ui| {
                let col_width = ui.available_width().min(960.0);
                let side_pad = ((ui.available_width() - col_width) * 0.5).max(0.0);

                ui.horizontal(|ui| {
                    if side_pad > 0.0 {
                        ui.add_space(side_pad);
                    }
                    ui.vertical(|ui| {
                        ui.set_width(col_width);

                        // Inline approval request banner when permission mode requires asking
                        let mut approval_decision: Option<bool> = None;
                        if let Some(req) = &self.pending_approval {
                            egui::Frame::none()
                                .fill(p.bg_elevated)
                                .stroke(Stroke::new(1.2_f32, p.amber))
                                .rounding(Rounding::same(10.0))
                                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let r = paint_icon_box(ui, 16.0);
                                        draw_shield_icon(ui.painter(), r, p.amber, false);
                                        ui.label(
                                            RichText::new(format!(
                                                "Permiso requerido para ejecutar: {}",
                                                req.tool_name
                                            ))
                                            .strong()
                                            .size(12.5)
                                            .color(p.text_primary),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new("Rechazar")
                                                                .color(p.red),
                                                        )
                                                        .rounding(Rounding::same(6.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    approval_decision = Some(false);
                                                }
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new("Permitir")
                                                                .strong()
                                                                .color(p.green),
                                                        )
                                                        .fill(p.green_bg)
                                                        .stroke(Stroke::new(
                                                            1.0_f32,
                                                            p.green_border,
                                                        ))
                                                        .rounding(Rounding::same(6.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    approval_decision = Some(true);
                                                }
                                            },
                                        );
                                    });
                                    let preview = if req.arguments.len() > 160 {
                                        format!("{}...", &req.arguments[..160])
                                    } else {
                                        req.arguments.clone()
                                    };
                                    ui.label(
                                        RichText::new(preview)
                                            .monospace()
                                            .size(11.0)
                                            .color(p.text_muted),
                                    );
                                });
                            ui.add_space(6.0);
                        }
                        if let Some(decision) = approval_decision {
                            if let Some(req) = self.pending_approval.take() {
                                let _ = req.reply_tx.send(decision);
                            }
                        }

                        // Main prompt box card (clean Antigravity style)
                        egui::Frame::none()
                            .fill(p.bg_surface)
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let text_edit = egui::TextEdit::multiline(&mut self.prompt_input)
                                        .hint_text("Pregunta cualquier cosa, usa /ls, /read, /search, /run...")
                                        .frame(false)
                                        .desired_rows(2)
                                        .desired_width(ui.available_width() - 88.0);
                                    let resp = ui.add(text_edit);
                                    let ctrl_enter = resp.has_focus()
                                        && ui.input(|i| {
                                            i.modifiers.ctrl && i.key_pressed(egui::Key::Enter)
                                        });

                                    let send_btn = ui.add_enabled(
                                        !self.is_busy,
                                        egui::Button::new(
                                            RichText::new("Enviar").strong().size(12.5),
                                        )
                                        .rounding(Rounding::same(8.0))
                                        .min_size(Vec2::new(76.0, 40.0)),
                                    );
                                    if send_btn.clicked() || ctrl_enter {
                                        self.send_prompt();
                                    }
                                });
                            });

                        ui.add_space(6.0);

                        // Bottom bar BELOW the main prompt box:
                        // Left: Model selector pill | Right: tok/s · Caché · Context ring · Permissions pill
                        ui.horizontal(|ui| {
                            self.render_bottom_model_pill(ui);
                            if let Some(status) = &self.model_fetch_status {
                                ui.label(RichText::new(status).size(11.0).color(p.text_muted));
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // Permissions selector pill (rightmost)
                                    self.render_bottom_permissions_pill(ui);
                                    ui.label(RichText::new("·").color(p.text_muted));

                                    // Context ring %
                                    let metrics = self.active_session().metrics.clone();
                                    ui.label(
                                        RichText::new(format!("{:.0}%", metrics.context_pct))
                                            .size(11.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    let ring_rect = paint_icon_box(ui, 14.0);
                                    draw_context_ring(
                                        ui.painter(),
                                        ring_rect,
                                        metrics.context_pct,
                                        p.border,
                                        p.green,
                                    );

                                    ui.label(RichText::new("·").color(p.text_muted));

                                    // Cache %
                                    ui.label(
                                        RichText::new(format!("{:.1}%", metrics.cache_hit_pct))
                                            .size(11.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.label(
                                        RichText::new("Caché").size(11.5).color(p.text_muted),
                                    );

                                    ui.label(RichText::new("·").color(p.text_muted));

                                    // tok/s
                                    ui.label(RichText::new("tok/s").size(11.5).color(p.text_muted));
                                    ui.label(
                                        RichText::new(format!("{:.1}", metrics.tokens_per_sec))
                                            .size(11.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                },
                            );
                        });
                    });
                });
            });
    }

    fn render_center_panel(&mut self, ctx: &egui::Context) {
        let p = self.palette();
        let should_scroll = self.scroll_to_bottom;
        let steps = self.active_session().steps.clone();
        let messages = self.active_session().messages.clone();

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(p.bg_canvas)
                    .inner_margin(egui::Margin::symmetric(0.0, 10.0)),
            )
            .show(ctx, |ui| {
                let avail_w = ui.available_width();
                let col_width = (avail_w - 40.0).clamp(320.0, 960.0);
                let side_pad = ((avail_w - col_width) * 0.5).max(16.0);

                // Live checklist steps bar pinned at top when present
                if !steps.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(side_pad);
                        egui::Frame::none()
                            .fill(p.bg_surface)
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(8.0)
                            .show(ui, |ui| {
                                ui.set_width(col_width - 16.0);
                                ui.horizontal_wrapped(|ui| {
                                    for st in &steps {
                                        let (icon, col) = match st.status {
                                            StepStatus::Done => ("[ok]", p.green),
                                            StepStatus::InProgress => ("[..]", p.amber),
                                            StepStatus::Failed => ("[x]", p.red),
                                            StepStatus::Pending => ("[ ]", p.text_muted),
                                        };
                                        ui.label(
                                            RichText::new(format!("{icon} {}", st.title))
                                                .size(12.0)
                                                .color(col),
                                        );
                                    }
                                });
                            });
                    });
                    ui.add_space(8.0);
                }

                // Direct child ScrollArea with clean right-edge scrollbar and no forced jump while typing
                egui::ScrollArea::vertical()
                    .id_salt("orbit_chat_scroll_v2")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(6.0);
                        for msg in &messages {
                            ui.horizontal(|ui| {
                                ui.add_space(side_pad);
                                ui.vertical(|ui| {
                                    ui.set_width(col_width);
                                    match msg.role {
                                        Role::User => {
                                            ui.horizontal(|ui| {
                                                let bubble_pad = (col_width * 0.22).max(0.0);
                                                ui.add_space(bubble_pad);
                                                egui::Frame::none()
                                                    .fill(p.bg_user_msg)
                                                    .stroke(Stroke::new(1.0_f32, p.border))
                                                    .rounding(Rounding::same(12.0))
                                                    .inner_margin(egui::Margin::symmetric(
                                                        12.0, 8.0,
                                                    ))
                                                    .show(ui, |ui| {
                                                        ui.set_max_width(
                                                            col_width - bubble_pad - 24.0,
                                                        );
                                                        ui.label(
                                                            RichText::new(&msg.content)
                                                                .size(13.5)
                                                                .color(p.text_primary),
                                                        );
                                                    });
                                            });
                                        }
                                        Role::Tool => {
                                            egui::Frame::none()
                                                .fill(p.bg_surface)
                                                .stroke(Stroke::new(1.0_f32, p.border))
                                                .rounding(Rounding::same(8.0))
                                                .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                                                .show(ui, |ui| {
                                                    ui.set_width(col_width - 20.0);
                                                    let tname = msg
                                                        .tool_name
                                                        .as_deref()
                                                        .unwrap_or("Herramienta");
                                                    ui.label(
                                                        RichText::new(tname)
                                                            .size(11.5)
                                                            .strong()
                                                            .color(p.green),
                                                    );
                                                    ui.label(
                                                        RichText::new(&msg.content)
                                                            .monospace()
                                                            .size(11.5)
                                                            .color(p.text_muted),
                                                    );
                                                });
                                        }
                                        Role::Assistant | Role::System => {
                                            ui.horizontal(|ui| {
                                                let r = paint_icon_box(ui, 13.0);
                                                ui.painter()
                                                    .circle_filled(r.center(), 3.5, p.accent);
                                                ui.label(
                                                    RichText::new("Orbit")
                                                        .strong()
                                                        .size(12.0)
                                                        .color(p.text_muted),
                                                );
                                                ui.label(
                                                    RichText::new(
                                                        msg.timestamp.format("%H:%M").to_string(),
                                                    )
                                                    .size(10.5)
                                                    .color(p.text_muted),
                                                );
                                            });
                                            ui.add_space(3.0);
                                            ui.label(
                                                RichText::new(&msg.content)
                                                    .size(13.5)
                                                    .color(p.text_primary),
                                            );
                                        }
                                    }
                                });
                            });
                            ui.add_space(12.0);
                        }

                        // Animated loading dots indicator while Orbit thinks or runs tools
                        if self.is_busy {
                            let time = ctx.input(|i| i.time);
                            ui.horizontal(|ui| {
                                ui.add_space(side_pad);
                                ui.vertical(|ui| {
                                    ui.set_width(col_width);
                                    egui::Frame::none()
                                        .fill(p.bg_surface)
                                        .stroke(Stroke::new(1.0_f32, p.border))
                                        .rounding(Rounding::same(10.0))
                                        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let dots_rect = ui
                                                    .allocate_exact_size(
                                                        Vec2::new(40.0, 18.0),
                                                        Sense::hover(),
                                                    )
                                                    .0;
                                                let painter = ui.painter();
                                                for idx in 0..3 {
                                                    let phase =
                                                        (time * 5.2 - idx as f64 * 0.55).sin();
                                                    let lift = (phase as f32).max(0.0) * 4.5;
                                                    let alpha =
                                                        (110.0 + (phase as f32 + 1.0) * 72.0)
                                                            .clamp(90.0, 255.0)
                                                            as u8;
                                                    let cx = dots_rect.left()
                                                        + 8.0
                                                        + idx as f32 * 12.0;
                                                    let cy = dots_rect.center().y + 1.5 - lift;
                                                    painter.circle_filled(
                                                        Pos2::new(cx, cy),
                                                        3.2,
                                                        Color32::from_rgba_unmultiplied(
                                                            p.accent.r(),
                                                            p.accent.g(),
                                                            p.accent.b(),
                                                            alpha,
                                                        ),
                                                    );
                                                }
                                                ui.add_space(4.0);
                                                ui.label(
                                                    RichText::new(&self.status_text)
                                                        .size(12.5)
                                                        .color(p.text_muted),
                                                );
                                            });
                                        });
                                });
                            });
                            ui.add_space(10.0);
                        }

                        // One-shot bottom anchor when a new message is added
                        let anchor = ui.allocate_space(Vec2::new(1.0, 4.0)).1;
                        if should_scroll {
                            ui.scroll_to_rect(anchor, Some(egui::Align::BOTTOM));
                        }
                    });
            });

        if should_scroll {
            self.scroll_to_bottom = false;
        }
    }

    fn render_bottom_model_pill(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let active_provider = self.state.provider.kind;
        let model_name = self.current_model_display_name();
        let thinking_label = self.state.provider.thinking_level.label();

        let frame = egui::Frame::none()
            .fill(if self.show_model_menu {
                p.green_bg
            } else {
                p.bg_surface
            })
            .stroke(Stroke::new(
                1.0_f32,
                if self.show_model_menu {
                    p.green_border
                } else {
                    p.border
                },
            ))
            .rounding(Rounding::same(8.0))
            .inner_margin(egui::Margin::symmetric(8.0, 4.0));

        let resp = frame
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    self.paint_provider_icon(ui, active_provider, 14.0);
                    ui.label(RichText::new(model_name).size(12.0).color(p.text_primary));
                    ui.label(
                        RichText::new(thinking_label)
                            .size(11.5)
                            .strong()
                            .color(p.green),
                    );
                    let chev = paint_icon_box(ui, 10.0);
                    draw_chevron_down(ui.painter(), chev, p.text_muted);
                });
            })
            .response;

        let click = ui.interact(resp.rect, ui.id().with("bottom_model_pill"), Sense::click());
        if click.hovered() && !self.show_model_menu {
            ui.painter().rect_stroke(
                resp.rect,
                Rounding::same(8.0),
                Stroke::new(1.0_f32, p.border_active),
            );
        }
        if click.clicked() {
            self.show_model_menu = !self.show_model_menu;
            if self.show_model_menu {
                self.show_permissions_menu = false;
            }
        }
    }

    fn render_bottom_permissions_pill(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let mode = self.state.permissions;

        let frame = egui::Frame::none()
            .fill(if self.show_permissions_menu {
                p.bg_elevated
            } else {
                Color32::TRANSPARENT
            })
            .stroke(if self.show_permissions_menu {
                Stroke::new(1.0_f32, p.border_active)
            } else {
                Stroke::NONE
            })
            .rounding(Rounding::same(6.0))
            .inner_margin(egui::Margin::symmetric(6.0, 3.0));

        let resp = frame
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let chev = paint_icon_box(ui, 10.0);
                    draw_chevron_down(ui.painter(), chev, p.text_muted);
                    ui.label(
                        RichText::new(mode.short_label())
                            .size(11.5)
                            .color(p.text_primary),
                    );
                    let icon_rect = paint_icon_box(ui, 13.0);
                    match mode {
                        PermissionMode::Turbo => draw_bolt_icon(ui.painter(), icon_rect, p.red),
                        PermissionMode::Default => {
                            draw_shield_icon(ui.painter(), icon_rect, p.text_muted, true)
                        }
                        PermissionMode::AskReview => {
                            draw_shield_icon(ui.painter(), icon_rect, p.text_muted, false)
                        }
                    }
                });
            })
            .response;

        let click = ui.interact(
            resp.rect,
            ui.id().with("bottom_permissions_pill"),
            Sense::click(),
        );
        if click.hovered() && !self.show_permissions_menu {
            ui.painter().rect_stroke(
                resp.rect,
                Rounding::same(6.0),
                Stroke::new(1.0_f32, p.border),
            );
        }
        if click.clicked() {
            self.show_permissions_menu = !self.show_permissions_menu;
            if self.show_permissions_menu {
                self.show_model_menu = false;
            }
        }
    }

    fn render_model_menu(&mut self, ctx: &egui::Context) {
        if !self.show_model_menu {
            return;
        }
        let p = self.palette();
        let mut close_menu = false;
        let mut open_usage = false;
        let mut trigger_refresh = false;
        let mut selected_choice: Option<(ProviderKind, String, Option<ThinkingLevel>)> = None;

        let panel_frame = egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .rounding(Rounding::same(12.0))
            .inner_margin(egui::Margin::same(12.0));

        egui::Window::new("model_selector_popover")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .frame(panel_frame)
            .default_width(340.0)
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(-160.0, -48.0))
            .show(ctx, |ui| {
                ui.set_min_width(330.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Modelo")
                            .size(13.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("x").on_hover_text("Cerrar").clicked() {
                            close_menu = true;
                        }
                        let is_fetching = self.model_fetch_rx.is_some();
                        let refresh_label = if is_fetching { "..." } else { "Actualizar" };
                        if ui
                            .add_enabled(!is_fetching, egui::Button::new(refresh_label).small())
                            .on_hover_text("Detectar modelos desde tu API")
                            .clicked()
                        {
                            trigger_refresh = true;
                        }
                    });
                });
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .max_height(265.0)
                    .show(ui, |ui| {
                        for opt in catalog_models() {
                            let is_active = self.state.provider.model == opt.id
                                && self.state.provider.kind == opt.provider;
                            let row_fill = if is_active {
                                p.green_bg
                            } else {
                                Color32::TRANSPARENT
                            };
                            let row_stroke = if is_active {
                                Stroke::new(1.2_f32, p.green_border)
                            } else {
                                Stroke::NONE
                            };

                            let frame_resp = egui::Frame::none()
                                .fill(row_fill)
                                .stroke(row_stroke)
                                .rounding(Rounding::same(8.0))
                                .inner_margin(egui::Margin::symmetric(10.0, 7.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        self.paint_provider_icon(ui, opt.provider, 15.0);
                                        ui.label(
                                            RichText::new(opt.display_name)
                                                .size(13.0)
                                                .color(p.text_primary),
                                        );
                                        let lvl_text = if is_active {
                                            self.state.provider.thinking_level.label()
                                        } else {
                                            opt.default_thinking.label()
                                        };
                                        ui.label(
                                            RichText::new(lvl_text)
                                                .size(12.5)
                                                .strong()
                                                .color(p.green),
                                        );
                                        if opt.is_new {
                                            egui::Frame::none()
                                                .fill(p.bg_elevated)
                                                .stroke(Stroke::new(1.0_f32, p.border))
                                                .rounding(Rounding::same(10.0))
                                                .inner_margin(egui::Margin::symmetric(6.0, 1.0))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new("Nuevo")
                                                            .size(10.5)
                                                            .color(p.text_muted),
                                                    );
                                                });
                                        }
                                        if is_active {
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    let chk = paint_icon_box(ui, 13.0);
                                                    draw_check_icon(ui.painter(), chk, p.green);
                                                },
                                            );
                                        }
                                    });
                                });

                            let click = ui.interact(
                                frame_resp.response.rect,
                                ui.id().with(opt.id),
                                Sense::click(),
                            );
                            if click.hovered() && !is_active {
                                ui.painter().rect_stroke(
                                    frame_resp.response.rect,
                                    Rounding::same(8.0),
                                    Stroke::new(1.0_f32, p.border),
                                );
                            }
                            if click.clicked() {
                                selected_choice = Some((
                                    opt.provider,
                                    opt.id.to_string(),
                                    Some(opt.default_thinking),
                                ));
                            }
                        }

                        let extras: Vec<String> = self
                            .fetched_models
                            .iter()
                            .filter(|id| !catalog_models().iter().any(|m| m.id == id.as_str()))
                            .cloned()
                            .collect();
                        if !extras.is_empty() {
                            ui.add_space(6.0);
                            ui.separator();
                            ui.label(
                                RichText::new("Detectados en tu API")
                                    .size(11.0)
                                    .color(p.text_muted),
                            );
                            for id in extras {
                                let is_active = self.state.provider.model == id;
                                if ui.selectable_label(is_active, &id).clicked() {
                                    selected_choice = Some((self.state.provider.kind, id, None));
                                }
                            }
                        }
                    });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Nivel de razonamiento")
                            .size(12.5)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(self.state.provider.thinking_level.label())
                                .size(12.5)
                                .strong()
                                .color(p.accent),
                        );
                    });
                });
                ui.add_space(4.0);

                let old_lvl = self.state.provider.thinking_level;
                self.render_reasoning_slider(ui);
                if self.state.provider.thinking_level != old_lvl {
                    self.persist();
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(2.0);

                let usage_resp = ui.add(
                    egui::Button::new(RichText::new("Ver uso").size(12.5).color(p.text_primary))
                        .fill(Color32::TRANSPARENT)
                        .min_size(Vec2::new(ui.available_width(), 24.0)),
                );
                if usage_resp.clicked() {
                    open_usage = true;
                }
            });

        if let Some((provider, model_id, default_lvl)) = selected_choice {
            if self.state.provider.kind != provider {
                self.state.provider.kind = provider;
                self.state.provider.base_url = provider.default_base_url().to_string();
            }
            self.state.provider.model = model_id;
            if let Some(lvl) = default_lvl {
                self.state.provider.thinking_level = lvl;
            }
            self.persist();
            self.status_text = format!(
                "{} ({})",
                self.current_model_display_name(),
                self.state.provider.thinking_level.label()
            );
            self.show_model_menu = false;
        }
        if trigger_refresh {
            self.trigger_model_fetch();
        }
        if open_usage {
            self.show_usage_window = true;
            self.show_model_menu = false;
        }
        if close_menu {
            self.show_model_menu = false;
        }
    }

    fn render_permissions_menu(&mut self, ctx: &egui::Context) {
        if !self.show_permissions_menu {
            return;
        }
        let p = self.palette();
        let mut chosen: Option<PermissionMode> = None;
        let mut close_menu = false;

        let panel_frame = egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .rounding(Rounding::same(12.0))
            .inner_margin(egui::Margin::same(12.0));

        egui::Window::new("permissions_selector_popover")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .frame(panel_frame)
            .default_width(340.0)
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-32.0, -48.0))
            .show(ctx, |ui| {
                ui.set_min_width(325.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Permisos")
                            .size(12.5)
                            .strong()
                            .color(p.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("x").clicked() {
                            close_menu = true;
                        }
                    });
                });
                ui.add_space(6.0);

                for mode in PermissionMode::all() {
                    let is_active = self.state.permissions == *mode;
                    let is_from_settings = self.state.default_permissions == *mode;
                    let row_fill = if is_active {
                        p.bg_elevated
                    } else {
                        Color32::TRANSPARENT
                    };
                    let row_stroke = if is_active {
                        Stroke::new(1.0_f32, p.border)
                    } else {
                        Stroke::NONE
                    };

                    let frame_resp = egui::Frame::none()
                        .fill(row_fill)
                        .stroke(row_stroke)
                        .rounding(Rounding::same(8.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let icon_rect = paint_icon_box(ui, 16.0);
                                match mode {
                                    PermissionMode::AskReview => {
                                        draw_shield_icon(ui.painter(), icon_rect, p.text_muted, false)
                                    }
                                    PermissionMode::Default => {
                                        draw_shield_icon(ui.painter(), icon_rect, p.text_muted, true)
                                    }
                                    PermissionMode::Turbo => {
                                        draw_bolt_icon(ui.painter(), icon_rect, p.red)
                                    }
                                }
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(mode.label())
                                                .size(13.0)
                                                .strong()
                                                .color(p.text_primary),
                                        );
                                        if is_from_settings {
                                            egui::Frame::none()
                                                .fill(p.bg_surface)
                                                .stroke(Stroke::new(1.0_f32, p.border))
                                                .rounding(Rounding::same(10.0))
                                                .inner_margin(egui::Margin::symmetric(6.0, 1.0))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new("De los ajustes")
                                                            .size(10.5)
                                                            .color(p.text_muted),
                                                    );
                                                });
                                        }
                                    });
                                    ui.label(
                                        RichText::new(mode.description())
                                            .size(11.5)
                                            .color(p.text_muted),
                                    );
                                });
                                if is_active {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let chk = paint_icon_box(ui, 13.0);
                                            draw_check_icon(ui.painter(), chk, p.text_primary);
                                        },
                                    );
                                }
                            });
                        });

                    let click = ui.interact(
                        frame_resp.response.rect,
                        ui.id().with(mode.label()),
                        Sense::click(),
                    );
                    if click.hovered() && !is_active {
                        ui.painter().rect_stroke(
                            frame_resp.response.rect,
                            Rounding::same(8.0),
                            Stroke::new(1.0_f32, p.border),
                        );
                    }
                    if click.clicked() {
                        chosen = Some(*mode);
                    }
                }
            });

        if let Some(m) = chosen {
            self.state.permissions = m;
            self.persist();
            self.show_permissions_menu = false;
        }
        if close_menu {
            self.show_permissions_menu = false;
        }
    }

    fn render_reasoning_slider(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let desired_size = Vec2::new(ui.available_width(), 34.0);
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());

        let track_rect =
            Rect::from_center_size(rect.center(), Vec2::new(rect.width() - 6.0, 26.0));
        let radius = track_rect.height() * 0.5;
        let step_count = 3.0_f32;

        if (response.clicked() || response.dragged()) && response.interact_pointer_pos().is_some()
        {
            let px = response.interact_pointer_pos().unwrap().x;
            let min_x = track_rect.left() + radius;
            let max_x = track_rect.right() - radius;
            let t = ((px - min_x) / (max_x - min_x)).clamp(0.0, 1.0);
            let idx = (t * step_count).round() as usize;
            self.state.provider.thinking_level = ThinkingLevel::from_index(idx);
        }

        let painter = ui.painter();
        let active_idx = self.state.provider.thinking_level.index();
        let frac = active_idx as f32 / step_count;
        let thumb_x =
            track_rect.left() + radius + frac * (track_rect.width() - track_rect.height());

        painter.rect_filled(track_rect, Rounding::same(radius), p.bg_sidebar);
        painter.rect_stroke(
            track_rect,
            Rounding::same(radius),
            Stroke::new(1.0_f32, p.border),
        );

        let fill_right = (thumb_x + 4.0).min(track_rect.right());
        let steps = 20;
        let start_x = track_rect.left();
        let total_w = (fill_right - start_x).max(0.0);
        if total_w > 4.0 {
            let seg_w = total_w / steps as f32;
            for i in 0..steps {
                let u = i as f32 / steps as f32;
                let r = (20.0 + u * 78.0) as u8;
                let g = (212.0 - u * 54.0) as u8;
                let b = (196.0 + u * 59.0) as u8;
                let seg = Rect::from_min_max(
                    Pos2::new(start_x + i as f32 * seg_w, track_rect.top() + 1.0),
                    Pos2::new(start_x + (i + 1) as f32 * seg_w + 0.5, track_rect.bottom() - 1.0),
                );
                let rnd = if i == 0 {
                    Rounding {
                        nw: radius,
                        sw: radius,
                        ne: 0.0,
                        se: 0.0,
                    }
                } else if i == steps - 1 {
                    Rounding {
                        nw: 0.0,
                        sw: 0.0,
                        ne: radius,
                        se: radius,
                    }
                } else {
                    Rounding::ZERO
                };
                painter.rect_filled(seg, rnd, Color32::from_rgb(r, g, b));
            }
            for (fx, fy, sr) in [(0.16, 0.35, 1.5), (0.38, 0.62, 1.2), (0.62, 0.38, 1.7)] {
                let sx = start_x + total_w * fx;
                let sy = track_rect.top() + track_rect.height() * fy;
                if sx < thumb_x - radius {
                    painter.circle_filled(
                        Pos2::new(sx, sy),
                        sr,
                        Color32::from_rgba_unmultiplied(230, 250, 255, 190),
                    );
                }
            }
        }

        for i in 0..=3 {
            let f = i as f32 / step_count;
            let dx = track_rect.left() + radius + f * (track_rect.width() - track_rect.height());
            if i > active_idx {
                painter.circle_filled(Pos2::new(dx, track_rect.center().y), 2.0, p.text_muted);
            }
        }

        painter.circle_filled(
            Pos2::new(thumb_x, track_rect.center().y),
            radius + 1.5,
            Color32::from_rgba_unmultiplied(110, 175, 255, 90),
        );
        painter.circle_filled(
            Pos2::new(thumb_x, track_rect.center().y),
            radius - 1.5,
            Color32::from_rgb(236, 242, 255),
        );
    }

    fn render_usage_window(&mut self, ctx: &egui::Context) {
        if !self.show_usage_window {
            return;
        }
        let p = self.palette();
        let mut open = self.show_usage_window;
        let session = self.active_session();
        let metrics = session.metrics.clone();
        let msg_count = session.messages.len();
        let tool_count = session.tool_log.len();

        egui::Window::new("Uso y Telemetría")
            .open(&mut open)
            .resizable(false)
            .default_width(320.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(format!("Proveedor: {}", self.state.provider.kind.label()))
                        .strong(),
                );
                ui.label(format!("Modelo activo: {}", self.state.provider.model));
                ui.label(format!(
                    "Razonamiento: {}",
                    self.state.provider.thinking_level.label()
                ));
                ui.separator();
                ui.label(format!("Velocidad: {:.1} tok/s", metrics.tokens_per_sec));
                ui.label(format!(
                    "Caché hit: {:.1}% ({} / {} tokens)",
                    metrics.cache_hit_pct, metrics.cached_tokens, metrics.prompt_tokens
                ));
                ui.label(format!(
                    "Contexto usado: {:.1}% (ventana {} tokens)",
                    metrics.context_pct, metrics.context_window
                ));
                ui.separator();
                ui.label(format!("Mensajes en sesión: {msg_count}"));
                ui.label(format!("Herramientas ejecutadas: {tool_count}"));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Métricas medidas en tiempo real desde las respuestas de tu API.",
                    )
                    .size(11.0)
                    .color(p.text_muted),
                );
            });
        if !open {
            self.show_usage_window = false;
        }
    }

    fn render_settings_window(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }
        let mut open = self.show_settings;
        egui::Window::new("Ajustes de Orbit")
            .open(&mut open)
            .resizable(true)
            .default_width(440.0)
            .show(ctx, |ui| {
                ui.label(RichText::new("Apariencia").strong());
                ui.horizontal(|ui| {
                    for mode in ThemeMode::all() {
                        if ui
                            .selectable_value(&mut self.state.theme, *mode, mode.label())
                            .clicked()
                        {
                            self.applied_theme = None;
                            self.persist();
                        }
                    }
                });
                ui.separator();

                ui.label(RichText::new("Permisos por defecto").strong());
                ui.horizontal(|ui| {
                    for pm in PermissionMode::all() {
                        if ui
                            .selectable_value(&mut self.state.default_permissions, *pm, pm.label())
                            .clicked()
                        {
                            self.state.permissions = *pm;
                            self.persist();
                        }
                    }
                });
                ui.separator();

                ui.label(RichText::new("Proveedor IA").strong());
                egui::ComboBox::from_label("Proveedor")
                    .selected_text(self.state.provider.kind.label())
                    .show_ui(ui, |ui| {
                        for kind in ProviderKind::all() {
                            if ui
                                .selectable_value(&mut self.state.provider.kind, *kind, kind.label())
                                .clicked()
                            {
                                self.state.provider.base_url = kind.default_base_url().to_string();
                                self.state.provider.model = kind.default_model().to_string();
                            }
                        }
                    });
                ui.add_space(4.0);
                ui.label("Base URL:");
                ui.text_edit_singleline(&mut self.state.provider.base_url);
                ui.label("Modelo:");
                ui.text_edit_singleline(&mut self.state.provider.model);
                ui.horizontal_wrapped(|ui| {
                    for preset in self.state.provider.kind.suggested_models() {
                        let is_selected = self.state.provider.model == *preset;
                        if ui.selectable_label(is_selected, *preset).clicked() {
                            self.state.provider.model = (*preset).to_string();
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label("API Key (no necesaria para Ollama local):");
                ui.add(egui::TextEdit::singleline(&mut self.state.provider.api_key).password(true));
                ui.add(
                    egui::Slider::new(&mut self.state.provider.temperature, 0.0..=1.5)
                        .text("Temperatura"),
                );
                ui.add(
                    egui::Slider::new(&mut self.state.provider.max_tool_rounds, 1..=20)
                        .text("Máx. rondas de herramientas"),
                );
                ui.add_space(8.0);
                if ui.button("Guardar configuración").clicked() {
                    self.persist();
                    self.status_text = "Configuración guardada".to_string();
                    self.show_settings = false;
                }
            });
        if !open {
            self.show_settings = false;
        }
    }
}

impl eframe::App for OrbitApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ensure_theme(ctx);
        self.poll_agent_events();
        self.poll_model_fetch();
        if self.is_busy || self.model_fetch_rx.is_some() {
            ctx.request_repaint();
        }
        self.render_top_bar(ctx);
        self.render_left_panel(ctx);
        self.render_right_panel(ctx);
        self.render_composer_panel(ctx);
        self.render_center_panel(ctx);
        self.render_model_menu(ctx);
        self.render_permissions_menu(ctx);
        self.render_usage_window(ctx);
        self.render_settings_window(ctx);
    }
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
        let is_dir = path.is_dir();
        out.push((name, path, is_dir));
    }
    out.sort_by(|a, b| match (a.2, b.2) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.0.to_lowercase().cmp(&b.0.to_lowercase()),
    });
    out
}

fn detect_system_light_theme(ctx: &egui::Context) -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(output) = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            if text.contains("0x1") {
                return true;
            }
            if text.contains("0x0") {
                return false;
            }
        }
    }
    ctx.system_theme() == Some(egui::Theme::Light)
}
