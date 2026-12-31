use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use chrono::Utc;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};
use uuid::Uuid;

use crate::provider::{fetch_available_models, run_agent_turn};
use crate::skills::{build_active_skills_prompt, load_skills};
use crate::store::{load_state, save_state};
use crate::tools::{run_shell_command, unified_diff};
use crate::types::{
    catalog_models, AgentEvent, AppStateData, Artifact, ChatMessage, ProviderKind, Role, Session,
    SkillInfo, StepStatus, ThinkingLevel,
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

pub struct OrbitApp {
    state: AppStateData,
    skills: Vec<SkillInfo>,
    left_tab: LeftTab,
    right_tab: RightTab,
    show_settings: bool,
    status_text: String,
    is_busy: bool,
    event_rx: Option<Receiver<AgentEvent>>,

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

    // Inline model selector popover & live model list
    show_model_menu: bool,
    show_usage_window: bool,
    fetched_models: Vec<String>,
    model_fetch_status: Option<String>,
    model_fetch_rx: Option<Receiver<Result<Vec<String>, String>>>,
}

impl OrbitApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_dark_theme(&cc.egui_ctx);

        let default_ws = std::env::current_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "/home/antigravity".to_string());

        let state = load_state(default_ws);
        let skills = load_skills(&state.skill_roots);
        let current_dir = PathBuf::from(&state.workspace);
        let dir_entries = read_dir_entries(&current_dir);

        Self {
            state,
            skills,
            left_tab: LeftTab::Files,
            right_tab: RightTab::Editor,
            show_settings: false,
            status_text: "Listo".to_string(),
            is_busy: false,
            event_rx: None,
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
            show_usage_window: false,
            fetched_models: Vec::new(),
            model_fetch_status: None,
            model_fetch_rx: None,
        }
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
            title: format!("Guardado: {}", path.file_name().unwrap_or_default().to_string_lossy()),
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

        let (history, is_first_user) = {
            let s = self.active_session_mut();
            let first = !s.messages.iter().any(|m| m.role == Role::User);
            s.messages.push(ChatMessage::new(Role::User, &input));
            if first {
                let short: String = input.chars().take(42).collect();
                s.title = short;
            }
            s.updated_at = Utc::now();
            (s.messages.clone(), first)
        };
        let _ = is_first_user;

        let config = self.state.provider.clone();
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
        self.status_text = "Pensando...".to_string();

        thread::spawn(move || {
            run_agent_turn(config, workspace, system_prompt, history, input, tx);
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
                AgentEvent::ToolExecuted(rec) => {
                    self.active_session_mut().tool_log.push(rec);
                }
                AgentEvent::ArtifactCreated(art) => {
                    let s = self.active_session_mut();
                    s.artifacts.push(art);
                    self.selected_artifact_idx = Some(s.artifacts.len() - 1);
                    self.right_tab = RightTab::Editor;
                    self.refresh_dir();
                }
                AgentEvent::MessageAdded(msg) => {
                    let s = self.active_session_mut();
                    s.messages.push(msg);
                    s.updated_at = Utc::now();
                }
                AgentEvent::Finished(res) => {
                    finished = true;
                    match res {
                        Ok(()) => self.status_text = "Listo".to_string(),
                        Err(e) => {
                            self.status_text = "Error".to_string();
                            self.active_session_mut()
                                .messages
                                .push(ChatMessage::new(Role::Assistant, format!("Error: {e}")));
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
                    self.model_fetch_status = Some(format!("{count} detectados"));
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

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_bar")
            .exact_height(46.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new("◉ ORBIT IDE")
                            .strong()
                            .size(16.0)
                            .color(Color32::from_rgb(96, 200, 255)),
                    );
                    ui.separator();

                    ui.label(RichText::new("Workspace:").color(Color32::from_gray(160)));
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.state.workspace)
                            .desired_width(240.0),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.current_dir = PathBuf::from(&self.state.workspace);
                        self.refresh_dir();
                        self.persist();
                    }
                    if ui.button("↻").on_hover_text("Recargar archivos y skills").clicked() {
                        self.current_dir = PathBuf::from(&self.state.workspace);
                        self.refresh_dir();
                        self.refresh_skills();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("+ Nueva sesión").clicked() {
                            let s = Session::new(&self.state.workspace);
                            self.state.active_session_id = s.id.clone();
                            self.state.sessions.insert(0, s);
                            self.selected_artifact_idx = None;
                            self.persist();
                        }
                        if ui.button("⚙ Ajustes").clicked() {
                            self.show_settings = !self.show_settings;
                        }
                        let model_pill = format!(
                            "✦ {} · {} ▾",
                            self.current_model_display_name(),
                            self.state.provider.thinking_level.label()
                        );
                        let pill_btn = egui::Button::new(
                            RichText::new(model_pill)
                                .size(12.0)
                                .color(Color32::from_rgb(130, 225, 175)),
                        )
                        .fill(if self.show_model_menu {
                            Color32::from_rgb(24, 58, 42)
                        } else {
                            Color32::from_rgb(26, 31, 40)
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if self.show_model_menu {
                                Color32::from_rgb(56, 155, 98)
                            } else {
                                Color32::from_rgb(52, 60, 74)
                            },
                        ))
                        .rounding(Rounding::same(6.0));
                        if ui
                            .add(pill_btn)
                            .on_hover_text("Cambiar modelo y nivel de razonamiento")
                            .clicked()
                        {
                            self.show_model_menu = !self.show_model_menu;
                        }
                        ui.separator();
                        let status_color = if self.is_busy {
                            Color32::from_rgb(255, 205, 95)
                        } else {
                            Color32::from_rgb(130, 145, 165)
                        };
                        ui.label(RichText::new(&self.status_text).size(12.0).color(status_color));
                    });
                });
            });
    }

    fn render_left_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("left_panel")
            .resizable(true)
            .default_width(250.0)
            .min_width(180.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.left_tab, LeftTab::Files, "Archivos");
                    ui.selectable_value(&mut self.left_tab, LeftTab::Sessions, "Sesiones");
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
                        && ui.small_button("×").on_hover_text("Eliminar").clicked()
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
        ui.horizontal(|ui| {
            if ui.small_button("⬆").on_hover_text("Subir carpeta").clicked() {
                if let Some(parent) = self.current_dir.parent() {
                    self.current_dir = parent.to_path_buf();
                    self.refresh_dir();
                }
            }
            ui.label(
                RichText::new(self.current_dir.display().to_string())
                    .size(11.0)
                    .color(Color32::from_gray(150)),
            );
        });
        ui.add_space(4.0);

        let mut next_dir = None;
        let mut open_path = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (name, path, is_dir) in &self.dir_entries {
                let label = if *is_dir {
                    format!("📁 {name}")
                } else {
                    format!("📄 {name}")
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
                    .desired_width(160.0),
            );
            if ui.small_button("↻").clicked() {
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
        }
    }

    fn render_right_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("right_panel")
            .resizable(true)
            .default_width(380.0)
            .min_width(240.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                let tool_count = self.active_session().tool_log.len();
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
        // Artifact strip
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
                            Color32::from_rgb(120, 230, 145)
                        } else if line.starts_with('-') && !line.starts_with("---") {
                            Color32::from_rgb(245, 120, 120)
                        } else if line.starts_with("@@") {
                            Color32::from_rgb(110, 190, 255)
                        } else {
                            Color32::from_gray(205)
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
                        .color(Color32::from_gray(175)),
                );
                if ui.button("💾 Guardar").clicked() {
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
                        .color(Color32::from_gray(135)),
                );
            });
        }
    }

    fn render_terminal_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("$").monospace().color(Color32::from_rgb(96, 200, 255)));
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.terminal_input)
                    .hint_text("Comando bash (ej. ls -la, cargo check)...")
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
                    let color = if *ok {
                        Color32::from_rgb(120, 230, 145)
                    } else {
                        Color32::from_rgb(245, 120, 120)
                    };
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
                            .color(Color32::from_gray(210)),
                    );
                    ui.add_space(6.0);
                }
            });
    }

    fn render_tools_tab(&self, ui: &mut egui::Ui) {
        let log = &self.active_session().tool_log;
        if log.is_empty() {
            ui.label(
                RichText::new("Aún no se han ejecutado herramientas en esta sesión.")
                    .color(Color32::from_gray(140)),
            );
            return;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for rec in log.iter().rev() {
                egui::Frame::none()
                    .fill(Color32::from_rgb(28, 32, 42))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let color = if rec.ok {
                                Color32::from_rgb(120, 230, 145)
                            } else {
                                Color32::from_rgb(245, 120, 120)
                            };
                            ui.label(RichText::new(&rec.name).strong().color(color));
                            ui.label(
                                RichText::new(rec.timestamp.format("%H:%M:%S").to_string())
                                    .size(10.5)
                                    .color(Color32::from_gray(140)),
                            );
                        });
                        ui.label(
                            RichText::new(&rec.arguments)
                                .monospace()
                                .size(11.0)
                                .color(Color32::from_rgb(150, 200, 255)),
                        );
                        ui.label(
                            RichText::new(&rec.output)
                                .monospace()
                                .size(11.0)
                                .color(Color32::from_gray(200)),
                        );
                    });
                ui.add_space(6.0);
            }
        });
    }

    fn render_center_panel(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // Live checklist steps bar
            let steps = self.active_session().steps.clone();
            if !steps.is_empty() {
                egui::Frame::none()
                    .fill(Color32::from_rgb(26, 31, 40))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for st in &steps {
                                let (icon, col) = match st.status {
                                    StepStatus::Done => ("✓", Color32::from_rgb(120, 230, 145)),
                                    StepStatus::InProgress => ("◐", Color32::from_rgb(255, 205, 95)),
                                    StepStatus::Failed => ("✗", Color32::from_rgb(245, 120, 120)),
                                    StepStatus::Pending => ("○", Color32::from_gray(145)),
                                };
                                ui.label(
                                    RichText::new(format!("{icon} {}", st.title))
                                        .size(12.0)
                                        .color(col),
                                );
                            }
                        });
                    });
                ui.add_space(6.0);
            }

            // Messages area
            let input_height = 132.0;
            let scroll_height = (ui.available_height() - input_height).max(80.0);
            egui::ScrollArea::vertical()
                .max_height(scroll_height)
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for msg in &self.active_session().messages {
                        let (bg, border, label, label_col) = match msg.role {
                            Role::User => (
                                Color32::from_rgb(31, 48, 69),
                                Color32::from_rgb(65, 120, 185),
                                "Tú",
                                Color32::from_rgb(130, 195, 255),
                            ),
                            Role::Tool => (
                                Color32::from_rgb(26, 34, 32),
                                Color32::from_rgb(62, 125, 98),
                                msg.tool_name.as_deref().unwrap_or("Herramienta"),
                                Color32::from_rgb(120, 230, 165),
                            ),
                            Role::Assistant | Role::System => (
                                Color32::from_rgb(26, 29, 37),
                                Color32::from_rgb(55, 62, 78),
                                "Orbit",
                                Color32::from_rgb(190, 170, 255),
                            ),
                        };

                        egui::Frame::none()
                            .fill(bg)
                            .stroke(Stroke::new(1.0_f32, border))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(label).strong().size(12.0).color(label_col));
                                    ui.label(
                                        RichText::new(msg.timestamp.format("%H:%M").to_string())
                                            .size(10.5)
                                            .color(Color32::from_gray(130)),
                                    );
                                });
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(&msg.content)
                                        .size(13.0)
                                        .color(Color32::from_gray(232)),
                                );
                            });
                        ui.add_space(8.0);
                    }
                });

            ui.separator();
            ui.horizontal(|ui| {
                let model_btn_text = format!(
                    "✦ {}  {} ▾",
                    self.current_model_display_name(),
                    self.state.provider.thinking_level.label()
                );
                let btn = egui::Button::new(
                    RichText::new(model_btn_text)
                        .size(11.5)
                        .color(Color32::from_rgb(130, 225, 175)),
                )
                .fill(if self.show_model_menu {
                    Color32::from_rgb(20, 52, 38)
                } else {
                    Color32::from_rgb(22, 26, 34)
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if self.show_model_menu {
                        Color32::from_rgb(56, 155, 98)
                    } else {
                        Color32::from_rgb(48, 56, 70)
                    },
                ))
                .rounding(Rounding::same(6.0));
                if ui.add(btn).clicked() {
                    self.show_model_menu = !self.show_model_menu;
                }
                if let Some(status) = &self.model_fetch_status {
                    ui.label(
                        RichText::new(status)
                            .size(10.5)
                            .color(Color32::from_gray(140)),
                    );
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let text_edit = egui::TextEdit::multiline(&mut self.prompt_input)
                    .hint_text("Escribe tu instrucción (o /ls, /read archivo, /search texto, /run cmd)...")
                    .desired_rows(3)
                    .desired_width(ui.available_width() - 95.0);
                let resp = ui.add(text_edit);
                let ctrl_enter = resp.has_focus()
                    && ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Enter));

                let send_btn = ui.add_enabled(
                    !self.is_busy,
                    egui::Button::new("Enviar ▶").min_size(Vec2::new(82.0, 54.0)),
                );
                if send_btn.clicked() || ctrl_enter {
                    self.send_prompt();
                }
            });
        });
    }

    fn render_model_menu(&mut self, ctx: &egui::Context) {
        if !self.show_model_menu {
            return;
        }

        let mut close_menu = false;
        let mut open_usage = false;
        let mut trigger_refresh = false;
        let mut selected_choice: Option<(ProviderKind, String, Option<ThinkingLevel>)> = None;

        let panel_frame = egui::Frame::none()
            .fill(Color32::from_rgb(18, 20, 26))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(46, 52, 66)))
            .rounding(Rounding::same(12.0))
            .inner_margin(egui::Margin::same(12.0));

        egui::Window::new("model_selector_popover")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .frame(panel_frame)
            .default_width(340.0)
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -120.0))
            .show(ctx, |ui| {
                ui.set_min_width(328.0);

                // Header: Modelo + refresh button
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Modelo")
                            .size(13.0)
                            .strong()
                            .color(Color32::from_gray(205)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("×")
                            .on_hover_text("Cerrar")
                            .clicked()
                        {
                            close_menu = true;
                        }
                        let is_fetching = self.model_fetch_rx.is_some();
                        let refresh_label = if is_fetching { "…" } else { "↻" };
                        if ui
                            .add_enabled(!is_fetching, egui::Button::new(refresh_label).small())
                            .on_hover_text("Actualizar modelos desde tu API")
                            .clicked()
                        {
                            trigger_refresh = true;
                        }
                    });
                });
                ui.add_space(6.0);

                // Catalog model rows
                egui::ScrollArea::vertical()
                    .max_height(265.0)
                    .show(ui, |ui| {
                        for opt in catalog_models() {
                            let is_active = self.state.provider.model == opt.id
                                && self.state.provider.kind == opt.provider;
                            let row_fill = if is_active {
                                Color32::from_rgb(16, 46, 33)
                            } else {
                                Color32::TRANSPARENT
                            };
                            let row_stroke = if is_active {
                                Stroke::new(1.2_f32, Color32::from_rgb(50, 152, 92))
                            } else {
                                Stroke::NONE
                            };

                            let (icon, icon_color) = match opt.provider {
                                ProviderKind::Gemini => ("✦", Color32::from_rgb(76, 198, 224)),
                                ProviderKind::Anthropic => ("✴", Color32::from_rgb(232, 138, 102)),
                                ProviderKind::OpenAiCompatible | ProviderKind::Ollama => {
                                    ("◎", Color32::from_rgb(168, 185, 220))
                                }
                            };

                            let frame_resp = egui::Frame::none()
                                .fill(row_fill)
                                .stroke(row_stroke)
                                .rounding(Rounding::same(8.0))
                                .inner_margin(egui::Margin::symmetric(10.0, 7.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(icon).size(14.0).color(icon_color));
                                        ui.label(
                                            RichText::new(opt.display_name)
                                                .size(13.0)
                                                .color(Color32::from_gray(236)),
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
                                                .color(Color32::from_rgb(78, 208, 128)),
                                        );
                                        if opt.is_new {
                                            egui::Frame::none()
                                                .fill(Color32::from_rgb(30, 34, 42))
                                                .stroke(Stroke::new(
                                                    1.0_f32,
                                                    Color32::from_rgb(66, 74, 88),
                                                ))
                                                .rounding(Rounding::same(10.0))
                                                .inner_margin(egui::Margin::symmetric(6.0, 1.0))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new("Nuevo")
                                                            .size(10.5)
                                                            .color(Color32::from_gray(190)),
                                                    );
                                                });
                                        }
                                        if is_active {
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new("✓")
                                                            .size(13.0)
                                                            .strong()
                                                            .color(Color32::from_rgb(
                                                                120, 232, 160,
                                                            )),
                                                    );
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
                                    Stroke::new(1.0_f32, Color32::from_rgb(70, 78, 94)),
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

                        // Extra models detected via live API refresh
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
                                    .color(Color32::from_gray(150)),
                            );
                            for id in extras {
                                let is_active = self.state.provider.model == id;
                                if ui.selectable_label(is_active, &id).clicked() {
                                    selected_choice =
                                        Some((self.state.provider.kind, id, None));
                                }
                            }
                        }
                    });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                // Reasoning level header + custom gradient slider
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Nivel de razonamiento")
                            .size(12.5)
                            .strong()
                            .color(Color32::from_gray(220)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(self.state.provider.thinking_level.label())
                                .size(12.5)
                                .strong()
                                .color(Color32::from_rgb(96, 168, 255)),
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

                // Footer: Ver uso >
                let usage_resp = ui.add(
                    egui::Button::new(
                        RichText::new("◔ Ver uso")
                            .size(12.5)
                            .color(Color32::from_gray(205)),
                    )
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
                "Modelo: {} ({})",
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

    fn render_reasoning_slider(&mut self, ui: &mut egui::Ui) {
        let desired_size = Vec2::new(ui.available_width(), 34.0);
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());

        let track_rect = Rect::from_center_size(
            rect.center(),
            Vec2::new(rect.width() - 6.0, 26.0),
        );
        let radius = track_rect.height() * 0.5;
        let step_count = 3.0_f32;

        if (response.clicked() || response.dragged()) && response.interact_pointer_pos().is_some() {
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

        // Track background
        painter.rect_filled(track_rect, Rounding::same(radius), Color32::from_rgb(13, 15, 20));
        painter.rect_stroke(
            track_rect,
            Rounding::same(radius),
            Stroke::new(1.0_f32, Color32::from_rgb(42, 48, 60)),
        );

        // Filled cyan -> blue gradient segments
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
            // Subtle glow sparkles inside gradient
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

        // Stop dots along the track
        for i in 0..=3 {
            let f = i as f32 / step_count;
            let dx = track_rect.left() + radius + f * (track_rect.width() - track_rect.height());
            if i > active_idx {
                painter.circle_filled(
                    Pos2::new(dx, track_rect.center().y),
                    2.0,
                    Color32::from_gray(110),
                );
            }
        }

        // Glowing white circular thumb
        painter.circle_filled(
            Pos2::new(thumb_x, track_rect.center().y),
            radius + 1.5,
            Color32::from_rgba_unmultiplied(110, 175, 255, 90),
        );
        painter.circle_filled(
            Pos2::new(thumb_x, track_rect.center().y),
            radius - 1.5,
            Color32::from_rgb(232, 240, 255),
        );
    }

    fn render_usage_window(&mut self, ctx: &egui::Context) {
        if !self.show_usage_window {
            return;
        }
        let mut open = self.show_usage_window;
        let session = self.active_session();
        let msg_count = session.messages.len();
        let tool_count = session.tool_log.len();
        let total_chars: usize = session.messages.iter().map(|m| m.content.len()).sum();
        let est_tokens = total_chars / 4;

        egui::Window::new("Uso de la sesión")
            .open(&mut open)
            .resizable(false)
            .default_width(300.0)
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
                ui.label(format!("Mensajes en sesión: {msg_count}"));
                ui.label(format!("Herramientas ejecutadas: {tool_count}"));
                ui.label(format!("Tokens estimados (historial): ~{est_tokens}"));
                ui.add_space(6.0);
                ui.label(
                    RichText::new("El consumo real y créditos se facturan en la cuenta de tu API key.")
                        .size(11.0)
                        .color(Color32::from_gray(145)),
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
        egui::Window::new("Ajustes del Proveedor IA")
            .open(&mut open)
            .resizable(true)
            .default_width(420.0)
            .show(ctx, |ui| {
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
        self.poll_agent_events();
        self.poll_model_fetch();
        if self.is_busy || self.model_fetch_rx.is_some() {
            ctx.request_repaint();
        }
        self.render_top_bar(ctx);
        self.render_left_panel(ctx);
        self.render_right_panel(ctx);
        self.render_center_panel(ctx);
        self.render_model_menu(ctx);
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

fn apply_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(17, 20, 26);
    visuals.window_fill = Color32::from_rgb(20, 24, 32);
    visuals.extreme_bg_color = Color32::from_rgb(12, 14, 19);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(30, 35, 46);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(44, 52, 68);
    visuals.selection.bg_fill = Color32::from_rgb(38, 108, 165);
    ctx.set_visuals(visuals);
}
