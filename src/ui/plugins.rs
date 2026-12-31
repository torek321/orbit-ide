use eframe::egui::{self, FontId, RichText, Rounding, Stroke};

use crate::customizations::hooks::count_hook_handlers;
use crate::customizations::mcp::{
    add_mcp_server, mcp_config_path, remove_mcp_server, save_mcp_config_raw, McpServerConfig,
};
use crate::customizations::migrate::migrate_legacy_workflows;
use crate::customizations::skills::create_skill_file;
use crate::ui::settings::toggle_switch;
use crate::ui::OrbitApp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginsTab {
    Plugins,
    SkillsRules,
    CustomAgents,
    McpServers,
    Marketplace,
}

pub fn render_plugins_view(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let is_knowledge = app.state.interface_layout == crate::types::InterfaceLayout::Knowledge;
    if is_knowledge
        && matches!(
            app.plugins_tab,
            PluginsTab::SkillsRules | PluginsTab::CustomAgents | PluginsTab::McpServers
        )
    {
        app.plugins_tab = PluginsTab::Plugins;
    }

    ui.horizontal(|ui| {
        ui.heading(RichText::new("Plugins / Customizations").color(p.text_primary));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Recargar").clicked() {
                app.refresh_customizations();
            }
            if !is_knowledge
                && ui
                    .button("+ Custom")
                    .on_hover_text("Registrar un servidor MCP remoto HTTPS en mcp_config.json")
                    .clicked()
            {
                app.plugins_tab = PluginsTab::McpServers;
                app.show_mcp_add_form = true;
            }
            if !is_knowledge
                && ui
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
        ui.selectable_value(&mut app.plugins_tab, PluginsTab::Plugins, "Installed");
        if !is_knowledge {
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
        }
        ui.selectable_value(&mut app.plugins_tab, PluginsTab::Marketplace, "Marketplace");
    });
    ui.separator();

    egui::ScrollArea::vertical().id_salt("plugins_view_scroll").show(ui, |ui| match app.plugins_tab {
        PluginsTab::Plugins => render_installed_plugins(app, ui),
        PluginsTab::SkillsRules => render_skills_and_rules(app, ui),
        PluginsTab::CustomAgents => render_custom_agents(app, ui),
        PluginsTab::McpServers => render_mcp_servers(app, ui),
        PluginsTab::Marketplace => render_marketplace(app, ui),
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
    let mut server_names: Vec<String> = app.mcp_config.mcp_servers.keys().cloned().collect();
    server_names.sort();

    let active_count = server_names
        .iter()
        .filter(|n| *app.state.mcp_enabled.get(*n).unwrap_or(&true))
        .count();
    let connected_count = app
        .mcp_statuses
        .iter()
        .filter(|s| s.connected && *app.state.mcp_enabled.get(&s.name).unwrap_or(&true))
        .count();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "{} servidores · {} activos · {} conectados",
                server_names.len(),
                active_count,
                connected_count
            ))
            .size(12.0)
            .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .selectable_label(app.show_mcp_json_editor, "Config JSON")
                .on_hover_text("Mostrar/ocultar el editor avanzado de mcp_config.json")
                .clicked()
            {
                app.show_mcp_json_editor = !app.show_mcp_json_editor;
            }
            if ui
                .selectable_label(app.show_mcp_add_form, "+ Agregar")
                .clicked()
            {
                app.show_mcp_add_form = !app.show_mcp_add_form;
            }
            let discovering = app.mcp_discover_rx.is_some();
            let lbl = if discovering {
                "Reconectando..."
            } else {
                "Reconectar todos"
            };
            if ui
                .add_enabled(!discovering && active_count > 0, egui::Button::new(lbl))
                .clicked()
            {
                app.trigger_mcp_discovery();
            }
        });
    });

    ui.add_space(10.0);

    // Optional collapsed form: add new MCP server
    if app.show_mcp_add_form {
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border_active))
            .rounding(Rounding::same(10.0))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Agregar servidor MCP").strong().color(p.text_primary));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Nombre:");
                    ui.add(egui::TextEdit::singleline(&mut app.new_mcp_name).desired_width(150.0));
                    ui.label("URL (HTTP opcional):");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.new_mcp_url)
                            .hint_text("https://...")
                            .desired_width(220.0),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Comando (stdio):");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.new_mcp_cmd)
                            .hint_text("npx / uvx / binario")
                            .desired_width(150.0),
                    );
                    ui.label("Args:");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.new_mcp_args)
                            .hint_text("-y @modelcontextprotocol/server-...")
                            .desired_width(220.0),
                    );
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Guardar servidor").clicked() {
                        let url_opt = {
                            let u = app.new_mcp_url.trim();
                            if u.is_empty() { None } else { Some(u.to_string()) }
                        };
                        let cmd_opt = {
                            let c = app.new_mcp_cmd.trim();
                            if c.is_empty() { None } else { Some(c.to_string()) }
                        };
                        let args: Vec<String> = app
                            .new_mcp_args
                            .split_whitespace()
                            .map(|s| s.to_string())
                            .collect();
                        let srv = McpServerConfig {
                            command: cmd_opt,
                            args,
                            url: url_opt,
                            ..Default::default()
                        };
                        let name = app.new_mcp_name.trim().to_string();
                        match add_mcp_server(&mut app.mcp_config, name.clone(), srv) {
                            Ok(raw) => {
                                app.mcp_config_raw = raw;
                                app.state.mcp_enabled.insert(name.clone(), true);
                                app.new_mcp_name.clear();
                                app.new_mcp_cmd.clear();
                                app.new_mcp_args.clear();
                                app.new_mcp_url.clear();
                                app.show_mcp_add_form = false;
                                app.status_text = format!("MCP '{name}' agregado");
                                app.persist();
                            }
                            Err(e) => app.status_text = e,
                        }
                    }
                    if ui.button("Cancelar").clicked() {
                        app.show_mcp_add_form = false;
                    }
                });
            });
        ui.add_space(10.0);
    }

    // Clean MCP server list (ONLY name, status, enable/disable toggle, reset, remove)
    if server_names.is_empty() {
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .rounding(Rounding::same(10.0))
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("No hay servidores MCP configurados todavía.")
                        .size(13.0)
                        .color(p.text_muted),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Pulsa \"+ Agregar\" para añadir uno o abre \"Config JSON\".")
                        .size(11.5)
                        .color(p.text_muted),
                );
            });
    } else {
        let mut to_reset: Option<String> = None;
        let mut to_remove: Option<String> = None;
        let mut toggle_changed = false;
        let discovering = app.mcp_discover_rx.is_some();

        for name in &server_names {
            let mut enabled = *app.state.mcp_enabled.get(name).unwrap_or(&true);
            let (connected_opt, tools_len, err_opt) = app
                .mcp_statuses
                .iter()
                .find(|s| &s.name == name)
                .map(|s| (Some(s.connected), s.tools.len(), s.error.clone()))
                .unwrap_or((None, 0, None));
            let transport = app
                .mcp_config
                .mcp_servers
                .get(name)
                .map(|c| c.transport_label())
                .unwrap_or("stdio");

            let (dot_col, state_label) = if !enabled {
                (p.text_muted, "Desactivado".to_string())
            } else if let Some(connected) = connected_opt {
                if connected {
                    (p.green, format!("Activo · {tools_len} tools"))
                } else {
                    (p.red, "Error".to_string())
                }
            } else {
                (p.amber, "Sin conectar".to_string())
            };

            egui::Frame::none()
                .fill(p.bg_surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .rounding(Rounding::same(10.0))
                .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        // Status dot
                        let (dot_rect, _) =
                            ui.allocate_exact_size(egui::Vec2::splat(10.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot_rect.center(), 4.5, dot_col);

                        ui.label(
                            RichText::new(name)
                                .strong()
                                .size(13.5)
                                .color(if enabled { p.text_primary } else { p.text_muted }),
                        );
                        ui.label(
                            RichText::new(format!("[{transport}]"))
                                .size(10.8)
                                .color(p.accent),
                        );
                        ui.label(RichText::new(state_label).size(11.5).color(dot_col));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button("Quitar")
                                .on_hover_text("Eliminar este servidor MCP")
                                .clicked()
                            {
                                to_remove = Some(name.clone());
                            }
                            if ui
                                .add_enabled(
                                    enabled && !discovering,
                                    egui::Button::new("Resetear").small(),
                                )
                                .on_hover_text("Reiniciar estado y reconectar este servidor MCP")
                                .clicked()
                            {
                                to_reset = Some(name.clone());
                            }
                            if toggle_switch(ui, &mut enabled, &p).changed() {
                                app.state.mcp_enabled.insert(name.clone(), enabled);
                                if !enabled {
                                    app.mcp_statuses.retain(|s| &s.name != name);
                                }
                                toggle_changed = true;
                            }
                        });
                    });

                    if enabled {
                        if let Some(err) = err_opt.as_deref() {
                            ui.add_space(4.0);
                            ui.label(RichText::new(err).size(11.0).color(p.red));
                        }
                    }
                });
            ui.add_space(6.0);
        }

        if toggle_changed {
            app.persist();
        }
        if let Some(name) = to_reset {
            app.reset_single_mcp(name);
        }
        if let Some(name) = to_remove {
            match remove_mcp_server(&mut app.mcp_config, &name) {
                Ok(raw) => {
                    app.mcp_config_raw = raw;
                    app.mcp_statuses.retain(|s| s.name != name);
                    app.state.mcp_enabled.remove(&name);
                    app.status_text = format!("MCP '{name}' eliminado");
                    app.persist();
                }
                Err(e) => app.status_text = e,
            }
        }
    }

    // Optional advanced JSON editor (collapsed by default)
    if app.show_mcp_json_editor {
        ui.add_space(12.0);
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .rounding(Rounding::same(10.0))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Avanzado — {}", mcp_config_path().display()))
                            .size(11.5)
                            .color(p.text_muted),
                    );
                    if ui.small_button("Copy Config File Path").clicked() {
                        let path_str = mcp_config_path().display().to_string();
                        ui.output_mut(|o| o.copied_text = path_str);
                        app.toast_message = Some((
                            "Ruta de mcp_config.json copiada".to_string(),
                            std::time::Instant::now() + std::time::Duration::from_secs(3),
                        ));
                    }
                });
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::multiline(&mut app.mcp_config_raw)
                        .font(FontId::monospace(12.0))
                        .desired_rows(8)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(4.0);
                if ui.button("Guardar mcp_config.json").clicked() {
                    match save_mcp_config_raw(&app.mcp_config_raw) {
                        Ok(cfg) => {
                            app.mcp_config = cfg;
                            app.status_text = "mcp_config.json guardado".to_string();
                        }
                        Err(e) => app.status_text = e,
                    }
                }
            });
    }
}

fn render_marketplace(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    ui.label(
        RichText::new("Catálogo curado local/offline de plantillas de Skills y servidores MCP listos para instalar.")
            .size(12.5)
            .color(p.text_muted),
    );
    ui.add_space(10.0);

    let skill_templates = [
        (
            "code-review",
            "Revisión de código",
            "Analiza PRs, seguridad, rendimiento y estilo idiomático en Rust.",
            "Revisa los cambios buscando bugs, casos borde, rendimiento y adherencia a convenciones Rust.",
        ),
        (
            "test-writer",
            "Generador de pruebas",
            "Crea pruebas unitarias y de integración robustas para módulos críticos.",
            "Escribe tests unitarios claros cubriendo rutas felices, límites y errores.",
        ),
        (
            "docs-writer",
            "Documentación técnica",
            "Genera README, guías de arquitectura y docstrings concisos.",
            "Documenta APIs públicas, decisiones de diseño y pasos de ejecución de forma clara y breve.",
        ),
    ];

    ui.label(RichText::new("Plantillas de Skills").strong().size(13.5).color(p.text_primary));
    ui.add_space(4.0);
    for (slug, title, desc, body) in skill_templates {
        let already = app.skills.iter().any(|s| s.name == slug);
        egui::Frame::none()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .rounding(Rounding::same(8.0))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).strong().size(13.0).color(p.text_primary));
                        ui.label(RichText::new(desc).size(11.5).color(p.text_muted));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if already {
                            ui.label(RichText::new("Instalado").size(11.5).color(p.green));
                        } else if ui.button("Instalar").clicked() {
                            match create_skill_file(&app.state.workspace, slug, desc, body) {
                                Ok(_) => {
                                    app.status_text = format!("Skill '{slug}' instalada");
                                    app.refresh_customizations();
                                }
                                Err(e) => app.status_text = e,
                            }
                        }
                    });
                });
            });
        ui.add_space(6.0);
    }

    if app.state.interface_layout != crate::types::InterfaceLayout::Knowledge {
        ui.add_space(10.0);
        ui.label(RichText::new("Plantillas de MCP").strong().size(13.5).color(p.text_primary));
        ui.add_space(4.0);
        let mcp_templates = [
            ("context7", "Context7 Docs MCP", "https://mcp.context7.com/mcp", "Documentación actualizada de librerías."),
            ("filesystem-local", "Filesystem Local (stdio)", "stdio://npx -y @modelcontextprotocol/server-filesystem .", "Acceso estructurado al workspace."),
        ];
        for (name, title, endpoint, desc) in mcp_templates {
            let already = app.mcp_config.mcp_servers.contains_key(name);
            egui::Frame::none()
                .fill(p.bg_surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .rounding(Rounding::same(8.0))
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(title).strong().size(13.0).color(p.text_primary));
                            ui.label(RichText::new(desc).size(11.5).color(p.text_muted));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if already {
                                ui.label(RichText::new("Configurado").size(11.5).color(p.green));
                            } else if ui.button("Añadir").clicked() {
                                let cfg = if let Some(cmd) = endpoint.strip_prefix("stdio://") {
                                    let mut parts = cmd.split_whitespace();
                                    let bin = parts.next().unwrap_or("npx").to_string();
                                    let args: Vec<String> = parts.map(|s| s.to_string()).collect();
                                    McpServerConfig {
                                        command: Some(bin),
                                        args,
                                        url: None,
                                        env: Default::default(),
                                        headers: Default::default(),
                                    }
                                } else {
                                    McpServerConfig {
                                        command: None,
                                        args: Vec::new(),
                                        url: Some(endpoint.to_string()),
                                        env: Default::default(),
                                        headers: Default::default(),
                                    }
                                };
                                match add_mcp_server(&mut app.mcp_config, name.to_string(), cfg) {
                                    Ok(raw) => {
                                        app.mcp_config_raw = raw;
                                        app.state.mcp_enabled.insert(name.to_string(), true);
                                        app.status_text = format!("MCP '{name}' añadido");
                                        app.persist();
                                    }
                                    Err(e) => app.status_text = e,
                                }
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }
    }
}

