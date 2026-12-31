use eframe::egui::{self, Color32, FontId, RichText, Rounding, Stroke};

use crate::ui::markdown::render_markdown;
use crate::ui::OrbitApp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuxTab {
    Editor,
    Terminal,
    Tools,
    Subagents,
    Tasks,
    Artifacts,
    Modified,
}

pub fn render_aux_pane(app: &mut OrbitApp, ctx: &egui::Context) {
    if !app.show_aux_panel {
        return;
    }
    let p = app.palette();
    let tool_count = app.active_session().tool_log.len();
    let sub_count = app.subagents.list().len();
    let task_count = app.tasks.list().len();
    let art_count = app.active_session().artifacts.len();
    let mod_count = app.active_session().modified_files.len();

    egui::SidePanel::right("orbit_aux_pane")
        .resizable(true)
        .default_width(390.0)
        .min_width(260.0)
        .frame(
            egui::Frame::none()
                .fill(p.bg_sidebar)
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(egui::Margin::same(8.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut app.aux_tab, AuxTab::Editor, "Editor");
                ui.selectable_value(&mut app.aux_tab, AuxTab::Terminal, "Terminal");
                ui.selectable_value(
                    &mut app.aux_tab,
                    AuxTab::Tools,
                    format!("Tools ({tool_count})"),
                );
                ui.selectable_value(
                    &mut app.aux_tab,
                    AuxTab::Subagents,
                    format!("Subagentes ({sub_count})"),
                );
                ui.selectable_value(
                    &mut app.aux_tab,
                    AuxTab::Tasks,
                    format!("Tareas ({task_count})"),
                );
                ui.selectable_value(
                    &mut app.aux_tab,
                    AuxTab::Artifacts,
                    format!("Artefactos ({art_count})"),
                );
                ui.selectable_value(
                    &mut app.aux_tab,
                    AuxTab::Modified,
                    format!("Modificados ({mod_count})"),
                );
            });
            ui.separator();

            match app.aux_tab {
                AuxTab::Editor => render_editor_tab(app, ui),
                AuxTab::Terminal => render_terminal_tab(app, ui),
                AuxTab::Tools => render_tools_tab(app, ui),
                AuxTab::Subagents => render_subagents_tab(app, ui),
                AuxTab::Tasks => render_tasks_tab(app, ui),
                AuxTab::Artifacts => render_artifacts_tab(app, ui),
                AuxTab::Modified => render_modified_tab(app, ui),
            }
        });
}

fn render_editor_tab(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    if let Some(idx) = app.selected_artifact_idx {
        if let Some(art) = app.active_session().artifacts.get(idx).cloned() {
            let mut close = false;
            ui.horizontal(|ui| {
                ui.label(RichText::new(&art.title).strong().color(p.text_primary));
                if ui.small_button("Cerrar").clicked() {
                    close = true;
                }
            });
            ui.separator();
            egui::ScrollArea::both().id_salt("aux_art_view").show(ui, |ui| {
                if let Some(diff) = &art.diff {
                    render_diff_lines(ui, diff, &p);
                } else {
                    render_markdown(ui, &art.content, &p, "aux_art_md");
                }
            });
            if close {
                app.selected_artifact_idx = None;
            }
            return;
        }
    }

    if let Some(path) = app.open_file_path.clone() {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(path.display().to_string())
                    .size(11.0)
                    .color(p.text_muted),
            );
            if ui.button("Guardar").clicked() {
                app.save_open_file();
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt("aux_editor_scroll").show(ui, |ui| {
            ui.add_sized(
                ui.available_size(),
                egui::TextEdit::multiline(&mut app.editor_buffer)
                    .font(FontId::monospace(12.2))
                    .lock_focus(true),
            );
        });
    } else {
        ui.label(RichText::new("Archivos del proyecto").strong().size(12.0));
        ui.horizontal(|ui| {
            if ui.small_button("..").clicked() {
                if let Some(parent) = app.current_dir.parent() {
                    app.current_dir = parent.to_path_buf();
                    app.refresh_dir();
                }
            }
            ui.label(
                RichText::new(app.current_dir.display().to_string())
                    .size(10.5)
                    .color(p.text_muted),
            );
        });
        ui.add_space(4.0);
        let mut next_dir = None;
        let mut open_path = None;
        egui::ScrollArea::vertical().id_salt("aux_files_scroll").show(ui, |ui| {
            for (name, path, is_dir) in &app.dir_entries {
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
            app.current_dir = d;
            app.refresh_dir();
        }
        if let Some(fp) = open_path {
            app.open_file(fp);
        }
    }
}

fn render_terminal_tab(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let sec = app.effective_security();
    ui.horizontal(|ui| {
        ui.label(RichText::new("$").monospace().color(p.accent));
        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.terminal.input)
                .hint_text("Comando (ej. cargo test)...")
                .font(FontId::monospace(12.2))
                .desired_width(ui.available_width() - 78.0),
        );
        let run_now = ui.button("Ejecutar").clicked()
            || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        if run_now {
            app.terminal.execute(&app.state.workspace, &sec);
            app.refresh_dir();
        }
    });
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("aux_term_scroll")
        .stick_to_bottom(true)
        .show(ui, |ui| {
            for entry in &app.terminal.history {
                let (badge, col) = if entry.ok {
                    ("OK", p.green)
                } else {
                    ("ERR", p.red)
                };
                ui.label(
                    RichText::new(format!("[{badge}] $ {}", entry.command))
                        .monospace()
                        .strong()
                        .size(11.5)
                        .color(col),
                );
                ui.label(
                    RichText::new(&entry.output)
                        .monospace()
                        .size(11.2)
                        .color(p.text_primary),
                );
                ui.add_space(6.0);
            }
        });
}

fn render_tools_tab(app: &OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let log = &app.active_session().tool_log;
    if log.is_empty() {
        ui.label(RichText::new("Sin herramientas ejecutadas aún.").color(p.text_muted));
        return;
    }
    egui::ScrollArea::vertical().id_salt("aux_tools_scroll").show(ui, |ui| {
        for rec in log.iter().rev() {
            egui::Frame::none()
                .fill(p.bg_elevated)
                .rounding(Rounding::same(6.0))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let col = if rec.ok { p.green } else { p.red };
                        ui.label(RichText::new(&rec.name).strong().color(col));
                        ui.label(
                            RichText::new(rec.timestamp.format("%H:%M:%S").to_string())
                                .size(10.5)
                                .color(p.text_muted),
                        );
                    });
                    ui.label(RichText::new(&rec.arguments).monospace().size(10.8).color(p.accent));
                    ui.label(
                        RichText::new(&rec.output)
                            .monospace()
                            .size(10.8)
                            .color(p.text_primary),
                    );
                });
            ui.add_space(6.0);
        }
    });
}

fn render_subagents_tab(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let list = app.subagents.list();
    ui.horizontal(|ui| {
        if ui.small_button("Detener todos").clicked() {
            app.subagents.kill_all(None);
        }
    });
    ui.add_space(4.0);
    if list.is_empty() {
        ui.label(
            RichText::new("Sin subagentes. Usa /teamwork o la herramienta invoke_subagent.")
                .color(p.text_muted),
        );
        return;
    }
    let mut kill_id = None;
    egui::ScrollArea::vertical().id_salt("aux_subagents_scroll").show(ui, |ui| {
        for sub in list {
            let state_col = match sub.state.label() {
                "done" => p.green,
                "error" | "killed" => p.red,
                _ => p.amber,
            };
            egui::Frame::none()
                .fill(p.bg_elevated)
                .rounding(Rounding::same(6.0))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&sub.role).strong().color(p.text_primary));
                        ui.label(RichText::new(sub.state.label()).size(11.0).color(state_col));
                        if sub.state.label() == "running" && ui.small_button("Kill").clicked() {
                            kill_id = Some(sub.id.clone());
                        }
                    });
                    ui.label(RichText::new(&sub.prompt).size(11.5).color(p.text_muted));
                    if !sub.output.is_empty() {
                        ui.label(RichText::new(&sub.output).size(11.5).color(p.text_primary));
                    }
                });
            ui.add_space(6.0);
        }
    });
    if let Some(id) = kill_id {
        app.subagents.kill(&id, None);
    }
}

fn render_tasks_tab(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let list = app.tasks.list();
    if list.is_empty() {
        ui.label(
            RichText::new("Sin tareas en segundo plano. Usa run_command con background=true.")
                .color(p.text_muted),
        );
        return;
    }
    let mut kill_id = None;
    egui::ScrollArea::vertical().id_salt("aux_tasks_scroll").show(ui, |ui| {
        for t in list {
            let state_col = match t.state.label() {
                "done" => p.green,
                "error" | "killed" => p.red,
                _ => p.amber,
            };
            egui::Frame::none()
                .fill(p.bg_elevated)
                .rounding(Rounding::same(6.0))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&t.id).monospace().strong().color(p.accent));
                        ui.label(RichText::new(t.state.label()).size(11.0).color(state_col));
                        if t.state.label() == "running" && ui.small_button("Detener").clicked() {
                            kill_id = Some(t.id.clone());
                        }
                    });
                    ui.label(RichText::new(format!("$ {}", t.command)).monospace().size(11.2));
                    if !t.output.is_empty() {
                        ui.label(
                            RichText::new(&t.output)
                                .monospace()
                                .size(10.8)
                                .color(p.text_muted),
                        );
                    }
                });
            ui.add_space(6.0);
        }
    });
    if let Some(id) = kill_id {
        let _ = app.tasks.kill(&id);
    }
}

fn render_artifacts_tab(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let arts = app.active_session().artifacts.clone();
    if arts.is_empty() {
        ui.label(RichText::new("Sin artefactos en esta sesión.").color(p.text_muted));
        return;
    }
    let mut pick = None;
    egui::ScrollArea::vertical().id_salt("aux_arts_scroll").show(ui, |ui| {
        for (idx, a) in arts.iter().enumerate() {
            if ui.selectable_label(app.selected_artifact_idx == Some(idx), &a.title).clicked() {
                pick = Some(idx);
            }
        }
    });
    if let Some(idx) = pick {
        app.selected_artifact_idx = Some(idx);
        app.aux_tab = AuxTab::Editor;
    }
}

fn render_modified_tab(app: &OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let files = &app.active_session().modified_files;
    if files.is_empty() {
        ui.label(RichText::new("Sin archivos modificados en esta sesión.").color(p.text_muted));
        return;
    }
    egui::ScrollArea::vertical().id_salt("aux_mod_scroll").show(ui, |ui| {
        for mf in files.iter().rev() {
            egui::Frame::none()
                .fill(p.bg_elevated)
                .rounding(Rounding::same(6.0))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&mf.path).strong().size(12.0));
                        ui.label(
                            RichText::new(format!("+{}", mf.added_lines))
                                .monospace()
                                .size(11.0)
                                .color(p.green),
                        );
                        ui.label(
                            RichText::new(format!("-{}", mf.removed_lines))
                                .monospace()
                                .size(11.0)
                                .color(p.red),
                        );
                    });
                    render_diff_lines(ui, &mf.diff, &p);
                });
            ui.add_space(6.0);
        }
    });
}

pub fn render_diff_lines(ui: &mut egui::Ui, diff_text: &str, p: &crate::ui::theme::Palette) {
    for line in diff_text.lines().take(180) {
        let color: Color32 = if line.starts_with('+') && !line.starts_with("+++") {
            p.green
        } else if line.starts_with('-') && !line.starts_with("---") {
            p.red
        } else if line.starts_with("@@") {
            p.accent
        } else {
            p.text_primary
        };
        ui.label(RichText::new(line).monospace().size(11.2).color(color));
    }
}
