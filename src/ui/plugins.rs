use eframe::egui::{self, FontId, RichText, Rounding, Stroke};

use crate::customizations::hooks::count_hook_handlers;
use crate::customizations::mcp::{mcp_config_path, save_mcp_config_raw};
use crate::customizations::migrate::migrate_legacy_workflows;
use crate::customizations::skills::create_skill_file;
use crate::ui::OrbitApp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginsTab {
    Plugins,
    SkillsRules,
    CustomAgents,
    McpServers,
}

pub fn render_plugins_view(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    ui.horizontal(|ui| {
        ui.heading(RichText::new("Plugins / Customizations").color(p.text_primary));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Recargar").clicked() {
                app.refresh_customizations();
            }
            if ui
                .button("Migrar workflows legacy")
                .on_hover_text("Convierte .agents/workflows/*.md a SKILL.md y respalda .md.bak")
                .clicked()
            {
                let report = migrate_legacy_workflows(&app.state.workspace);
                app.migration_summary = if report.is_empty() {
                    Some("No se encontraron workflows legacy pendientes.".to_string())
                } else {
                    Some(
                        report
                            .iter()
                            .map(|r| format!("[{}] {} -> {}", r.scope, r.name, r.status))
                            .collect::<Vec<_>>()
                            .join("\n"),
                    )
                };
                app.refresh_customizations();
            }
        });
    });

    if let Some(msg) = &app.migration_summary {
        egui::Frame::none()
            .fill(p.bg_elevated)
            .stroke(Stroke::new(1.0_f32, p.accent))
            .rounding(Rounding::same(8.0))
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.label(RichText::new(msg).size(12.0).color(p.text_primary));
            });
        ui.add_space(6.0);
    }

    ui.horizontal(|ui| {
        ui.selectable_value(&mut app.plugins_tab, PluginsTab::Plugins, "Plugins");
        ui.selectable_value(
            &mut app.plugins_tab,
            PluginsTab::SkillsRules,
            format!(
                "Skills & Rules ({}/{}) · Hooks ({})",
                app.skills.len(),
                app.rules.len(),
                count_hook_handlers(&app.hooks)
            ),
        );
        ui.selectable_value(
            &mut app.plugins_tab,
            PluginsTab::CustomAgents,
            format!("Custom Agents ({})", app.custom_agents.len()),
        );
        ui.selectable_value(
            &mut app.plugins_tab,
            PluginsTab::McpServers,
            format!("MCP Servers ({})", app.mcp_config.mcp_servers.len()),
        );
    });
    ui.separator();

    egui::ScrollArea::vertical().id_salt("plugins_view_scroll").show(ui, |ui| match app.plugins_tab {
        PluginsTab::Plugins => render_installed_plugins(app, ui),
        PluginsTab::SkillsRules => render_skills_and_rules(app, ui),
        PluginsTab::CustomAgents => render_custom_agents(app, ui),
        PluginsTab::McpServers => render_mcp_servers(app, ui),
    });
}

fn render_installed_plugins(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    if app.plugins.is_empty() {
        ui.label(
            RichText::new("No hay plugins instalados en .agents/plugins/ ni ~/.gemini/config/plugins/.")
                .color(p.text_muted),
        );
        return;
    }
    let mut changed = false;
    for pl in &mut app.plugins {
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .rounding(Rounding::same(8.0))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut pl.enabled, "").changed() {
                        app.state.plugin_enabled.insert(pl.dir_name.clone(), pl.enabled);
                        changed = true;
                    }
                    ui.label(RichText::new(&pl.name).strong().size(13.5));
                    ui.label(
                        RichText::new(format!(
                            "Skills: {} · Rules: {} · Hooks: {} · MCP: {}",
                            pl.skills_count, pl.rules_count, pl.hooks_count, pl.mcp_count
                        ))
                        .size(11.0)
                        .color(p.text_muted),
                    );
                });
                ui.label(RichText::new(&pl.description).size(12.0).color(p.text_muted));
            });
        ui.add_space(6.0);
    }
    if changed {
        app.persist();
    }
}

fn render_skills_and_rules(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    ui.collapsing("Crear nueva Skill (SKILL.md en workspace)", |ui| {
        ui.horizontal(|ui| {
            ui.label("Nombre:");
            ui.text_edit_singleline(&mut app.new_skill_name);
        });
        ui.horizontal(|ui| {
            ui.label("Descripción:");
            ui.text_edit_singleline(&mut app.new_skill_desc);
        });
        ui.add(
            egui::TextEdit::multiline(&mut app.new_skill_body)
                .hint_text("# Instrucciones paso a paso...")
                .desired_rows(4)
                .desired_width(f32::INFINITY),
        );
        if ui.button("Guardar SKILL.md").clicked() {
            match create_skill_file(
                &app.state.workspace,
                &app.new_skill_name,
                &app.new_skill_desc,
                &app.new_skill_body,
            ) {
                Ok(path) => {
                    app.status_text = format!("Skill creada: {}", path.display());
                    app.new_skill_name.clear();
                    app.new_skill_desc.clear();
                    app.new_skill_body.clear();
                    app.refresh_customizations();
                }
                Err(e) => app.status_text = e,
            }
        }
    });
    ui.add_space(8.0);

    ui.label(RichText::new("Skills (precedencia: workspace > config > global > builtin)").strong());
    for s in &mut app.skills {
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .rounding(Rounding::same(8.0))
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut s.active, "");
                    ui.label(RichText::new(&s.name).strong());
                    ui.label(RichText::new(format!("[{}]", s.scope)).size(10.5).color(p.accent));
                });
                ui.label(RichText::new(&s.description).size(11.5).color(p.text_muted));
            });
        ui.add_space(4.0);
    }

    ui.add_space(10.0);
    ui.label(RichText::new("Rules (GEMINI.md / AGENTS.md / .agents/rules)").strong());
    if app.rules.is_empty() {
        ui.label(RichText::new("No se encontraron reglas.").color(p.text_muted));
    }
    for r in &mut app.rules {
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .rounding(Rounding::same(8.0))
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut r.active, "");
                    ui.label(RichText::new(&r.name).strong());
                    ui.label(RichText::new(format!("[{}]", r.scope)).size(10.5).color(p.green));
                    if r.truncated {
                        ui.label(RichText::new("(truncada 24KB)").size(10.5).color(p.amber));
                    }
                });
                ui.label(RichText::new(&r.path).size(10.5).color(p.text_muted));
            });
        ui.add_space(4.0);
    }
}

fn render_custom_agents(app: &OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    for ag in &app.custom_agents {
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .rounding(Rounding::same(8.0))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&ag.name).strong().size(13.5));
                    if let Some(m) = &ag.model {
                        ui.label(RichText::new(m).size(11.0).color(p.accent));
                    }
                });
                ui.label(RichText::new(&ag.description).size(12.0).color(p.text_muted));
            });
        ui.add_space(6.0);
    }
}

fn render_mcp_servers(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    ui.label(
        RichText::new(format!("Archivo: {}", mcp_config_path().display()))
            .size(11.5)
            .color(p.text_muted),
    );
    ui.add_space(4.0);
    ui.add(
        egui::TextEdit::multiline(&mut app.mcp_config_raw)
            .font(FontId::monospace(12.0))
            .desired_rows(8)
            .desired_width(f32::INFINITY),
    );
    ui.horizontal(|ui| {
        if ui.button("Guardar mcp_config.json").clicked() {
            match save_mcp_config_raw(&app.mcp_config_raw) {
                Ok(cfg) => {
                    app.mcp_config = cfg;
                    app.status_text = "mcp_config.json guardado".to_string();
                }
                Err(e) => app.status_text = e,
            }
        }
        let discovering = app.mcp_discover_rx.is_some();
        let lbl = if discovering {
            "Descubriendo..."
        } else {
            "Conectar y descubrir tools"
        };
        if ui
            .add_enabled(!discovering, egui::Button::new(lbl))
            .clicked()
        {
            app.trigger_mcp_discovery();
        }
    });
    ui.add_space(8.0);
    for st in &app.mcp_statuses {
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(
                1.0_f32,
                if st.connected { p.green_border } else { p.red },
            ))
            .rounding(Rounding::same(8.0))
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&st.name).strong());
                    ui.label(RichText::new(format!("[{}]", st.transport)).size(11.0).color(p.accent));
                    ui.label(
                        RichText::new(if st.connected {
                            format!("Conectado ({} tools)", st.tools.len())
                        } else {
                            "Error".to_string()
                        })
                        .size(11.5)
                        .color(if st.connected { p.green } else { p.red }),
                    );
                });
                if let Some(err) = &st.error {
                    ui.label(RichText::new(err).size(11.0).color(p.red));
                }
                for t in &st.tools {
                    ui.label(
                        RichText::new(format!("  • {} — {}", t.name, t.description))
                            .size(11.0)
                            .color(p.text_muted),
                    );
                }
            });
        ui.add_space(6.0);
    }
}
