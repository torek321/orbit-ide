use eframe::egui::{self, RichText, Rounding, Stroke};

use crate::types::{AccessPolicy, PermissionMode, Project, ProviderKind, ThemeMode};
use crate::ui::OrbitApp;

pub fn render_projects_view(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    ui.heading(RichText::new("Proyectos").color(p.text_primary));
    ui.label(
        RichText::new("Gestiona múltiples workspaces con overrides de seguridad por proyecto.")
            .size(12.5)
            .color(p.text_muted),
    );
    ui.add_space(10.0);

    egui::Frame::none()
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(10.0))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Nombre:");
                ui.add(egui::TextEdit::singleline(&mut app.new_project_name).desired_width(150.0));
                ui.label("Ruta:");
                ui.add(egui::TextEdit::singleline(&mut app.new_project_path).desired_width(280.0));
                if ui.button("Agregar proyecto").clicked() {
                    let name = app.new_project_name.trim().to_string();
                    let path = app.new_project_path.trim().to_string();
                    if !name.is_empty() && !path.is_empty() {
                        let proj = Project::new(name, &path);
                        app.state.active_project_id = Some(proj.id.clone());
                        app.state.workspace = path.clone();
                        app.current_dir = std::path::PathBuf::from(path);
                        app.state.projects.push(proj);
                        app.new_project_name.clear();
                        app.new_project_path.clear();
                        app.refresh_dir();
                        app.refresh_customizations();
                        app.persist();
                    }
                }
            });
        });

    ui.add_space(12.0);
    let active_pid = app.state.active_project_id.clone();
    let mut activate_id = None;
    let mut delete_id = None;
    let mut changed = false;

    for proj in &mut app.state.projects {
        let is_active = active_pid.as_deref() == Some(proj.id.as_str());
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(
                1.0_f32,
                if is_active { p.accent } else { p.border },
            ))
            .rounding(Rounding::same(10.0))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&proj.name).strong().size(14.0));
                    ui.label(RichText::new(&proj.path).size(11.5).color(p.text_muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Eliminar").clicked() {
                            delete_id = Some(proj.id.clone());
                        }
                        if !is_active && ui.button("Activar").clicked() {
                            activate_id = Some((proj.id.clone(), proj.path.clone()));
                        }
                        if is_active {
                            ui.label(RichText::new("Activo").strong().color(p.green));
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Override política:").size(11.5).color(p.text_muted));
                    if ui
                        .selectable_label(proj.overrides.tool_policy.is_none(), "Global")
                        .clicked()
                    {
                        proj.overrides.tool_policy = None;
                        changed = true;
                    }
                    for pm in PermissionMode::all() {
                        if ui
                            .selectable_label(proj.overrides.tool_policy == Some(*pm), pm.short_label())
                            .clicked()
                        {
                            proj.overrides.tool_policy = Some(*pm);
                            changed = true;
                        }
                    }
                    let mut sb = proj.overrides.sandbox_enabled.unwrap_or(true);
                    if ui.checkbox(&mut sb, "Sandbox").changed() {
                        proj.overrides.sandbox_enabled = Some(sb);
                        changed = true;
                    }
                });
            });
        ui.add_space(8.0);
    }

    if let Some((pid, path)) = activate_id {
        app.state.active_project_id = Some(pid);
        app.state.workspace = path.clone();
        app.current_dir = std::path::PathBuf::from(path);
        app.refresh_dir();
        app.refresh_customizations();
        changed = true;
    }
    if let Some(pid) = delete_id {
        if app.state.projects.len() > 1 {
            app.state.projects.retain(|pr| pr.id != pid);
            if app.state.active_project_id.as_deref() == Some(pid.as_str()) {
                app.state.active_project_id = app.state.projects.first().map(|pr| pr.id.clone());
            }
            changed = true;
        }
    }
    if changed {
        app.persist();
    }
}

pub fn render_settings_view(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    ui.heading(RichText::new("Ajustes de Orbit").color(p.text_primary));
    ui.add_space(8.0);

    egui::ScrollArea::vertical().id_salt("settings_scroll").show(ui, |ui| {
        // Appearance
        section_card(ui, &p, "Apariencia", |ui| {
            ui.horizontal(|ui| {
                ui.label("Tema:");
                for mode in ThemeMode::all() {
                    if ui
                        .selectable_value(&mut app.state.theme, *mode, mode.label())
                        .clicked()
                    {
                        app.applied_theme = None;
                        app.persist();
                    }
                }
            });
            ui.add(
                egui::Slider::new(&mut app.state.conversation_width, 640.0..=1280.0)
                    .text("Ancho del chat (px)"),
            );
            ui.checkbox(&mut app.state.notifications_enabled, "Notificaciones al completar tareas");
        });

        ui.add_space(10.0);

        // Provider & Streaming
        section_card(ui, &p, "Proveedor IA & Streaming", |ui| {
            egui::ComboBox::from_label("Proveedor")
                .selected_text(app.state.provider.kind.label())
                .show_ui(ui, |ui| {
                    for kind in ProviderKind::all() {
                        if ui
                            .selectable_value(&mut app.state.provider.kind, *kind, kind.label())
                            .clicked()
                        {
                            app.state.provider.base_url = kind.default_base_url().to_string();
                            app.state.provider.model = kind.default_model().to_string();
                        }
                    }
                });
            ui.add_space(4.0);
            ui.label("Base URL:");
            ui.text_edit_singleline(&mut app.state.provider.base_url);
            ui.label("Modelo:");
            ui.text_edit_singleline(&mut app.state.provider.model);
            ui.horizontal_wrapped(|ui| {
                for preset in app.state.provider.kind.suggested_models() {
                    let is_sel = app.state.provider.model == *preset;
                    if ui.selectable_label(is_sel, *preset).clicked() {
                        app.state.provider.model = (*preset).to_string();
                    }
                }
            });
            ui.label("API Key (no necesaria para Ollama local):");
            ui.add(egui::TextEdit::singleline(&mut app.state.provider.api_key).password(true));
            ui.checkbox(&mut app.state.provider.streaming, "Streaming SSE en vivo (Gemini)");
            ui.add(
                egui::Slider::new(&mut app.state.provider.temperature, 0.0..=1.5)
                    .text("Temperatura"),
            );
            ui.add(
                egui::Slider::new(&mut app.state.provider.max_tool_rounds, 1..=25)
                    .text("Máx. rondas de herramientas"),
            );
        });

        ui.add_space(10.0);

        // Security & Permissions
        section_card(ui, &p, "Seguridad y Permisos Globales", |ui| {
            ui.label("Tool Execution Policy:");
            ui.horizontal_wrapped(|ui| {
                for pm in PermissionMode::all() {
                    if ui
                        .selectable_value(&mut app.state.security.tool_policy, *pm, pm.label())
                        .clicked()
                    {
                        app.persist();
                    }
                }
            });
            ui.checkbox(
                &mut app.state.security.sandbox_enabled,
                "Activar Sandbox de comandos (cwd aislado, sin secretos en env)",
            );
            ui.add(
                egui::Slider::new(&mut app.state.security.command_timeout_secs, 5..=300)
                    .text("Timeout comandos (s)"),
            );
            ui.horizontal(|ui| {
                ui.label("Acceso fuera del workspace:");
                for pol in AccessPolicy::all() {
                    ui.selectable_value(
                        &mut app.state.security.non_workspace_access,
                        *pol,
                        pol.label(),
                    );
                }
            });
            ui.horizontal(|ui| {
                ui.label("Política de Internet:");
                for pol in AccessPolicy::all() {
                    ui.selectable_value(
                        &mut app.state.security.internet_policy,
                        *pol,
                        pol.label(),
                    );
                }
            });

            ui.separator();
            ui.label("Command Allowlist (un prefijo por línea):");
            let mut allow_text = app.state.security.command_allowlist.join("\n");
            if ui
                .add(egui::TextEdit::multiline(&mut allow_text).desired_rows(3).desired_width(f32::INFINITY))
                .changed()
            {
                app.state.security.command_allowlist = allow_text
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
            }

            ui.label("Command Denylist (un patrón por línea):");
            let mut deny_text = app.state.security.command_denylist.join("\n");
            if ui
                .add(egui::TextEdit::multiline(&mut deny_text).desired_rows(3).desired_width(f32::INFINITY))
                .changed()
            {
                app.state.security.command_denylist = deny_text
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
            }
        });

        ui.add_space(10.0);
        if ui.button(RichText::new("Guardar configuración").strong()).clicked() {
            app.persist();
            app.status_text = "Configuración guardada".to_string();
        }
    });
}

fn section_card(
    ui: &mut egui::Ui,
    p: &crate::ui::theme::Palette,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::none()
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(10.0))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).strong().size(14.0).color(p.text_primary));
            ui.add_space(6.0);
            add_contents(ui);
        });
}
