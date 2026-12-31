use eframe::egui::{self, Color32, Pos2, RichText, Rounding, Sense, Stroke, Vec2};

use crate::icons::{
    draw_bolt_icon, draw_clock_icon, draw_folder_icon, draw_gear_icon, draw_grid_icon,
    draw_search_icon, draw_shield_icon, paint_icon_box,
};
use crate::types::{
    AccessPolicy, BackgroundKind, InterfaceLayout, ModelSelectorStyle, PermissionMode, Project,
    ProviderKind, QueueMode, SendShortcut, ShortcutConfig, ThemeMode,
};
use crate::ui::background::browse_background_file;
use crate::ui::theme::{contrast_ratio, Palette};
use crate::ui::OrbitApp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    General,
    Appearance,
    Shortcuts,
    Notifications,
    Models,
    Usage,
    Permissions,
    Environments,
}

impl SettingsSection {
    fn matches_query(self, q: &str) -> bool {
        if q.is_empty() {
            return true;
        }
        let hay = match self {
            Self::General => "general diseño interfaz cola entrada aplicacion version",
            Self::Appearance => "aspecto apariencia tema fondo animado gif mp4 video imagen texto transparencia reducir movimiento espacio planetas saturno agujero negro nebulosa sistema solar meteoros estrellas",
            Self::Shortcuts => "combinaciones teclas atajos enter intro ctrl enviar mensaje",
            Self::Notifications => "notificaciones alertas sonido tareas",
            Self::Models => "modelos proveedor api key streaming temperatura thinking gemini openai anthropic ollama selector tabla periodica clasico prism",
            Self::Usage => "uso tokens cache contexto velocidad",
            Self::Permissions => "permisos seguridad sandbox allowlist denylist internet",
            Self::Environments => "entornos proyectos workspaces rutas override",
        };
        hay.contains(q)
    }
}

pub fn render_projects_view(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    ui.heading(RichText::new("Proyectos").color(p.text_primary));
    ui.label(
        RichText::new("Gestiona múltiples workspaces con overrides de seguridad por proyecto.")
            .size(12.5)
            .color(p.text_muted),
    );
    ui.add_space(10.0);
    render_environments_inner(app, ui, &p);
}

pub fn render_settings_view(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let q = app.settings_search.trim().to_lowercase();

    let total_w = ui.available_width();
    let total_h = ui.available_height().max(320.0);
    let gap = 18.0_f32;
    let nav_w = 224.0_f32.min((total_w * 0.28).max(180.0));
    let content_w = (total_w - nav_w - gap).max(260.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;

        // Left navigation rail — explicit top-down vertical layout
        ui.allocate_ui_with_layout(
            Vec2::new(nav_w, total_h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::Frame::none()
                    .fill(p.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(10.0, 10.0))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width((nav_w - 22.0).max(140.0));
                            ui.set_min_height((total_h - 22.0).max(260.0));

                            // Search bar: Buscar ajustes
                            egui::Frame::none()
                                .fill(p.bg_surface)
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .rounding(Rounding::same(8.0))
                                .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let r = paint_icon_box(ui, 12.0);
                                        draw_search_icon(ui.painter(), r, p.text_muted);
                                        ui.add(
                                            egui::TextEdit::singleline(&mut app.settings_search)
                                                .frame(false)
                                                .hint_text("Buscar ajustes")
                                                .desired_width((ui.available_width() - 4.0).max(60.0)),
                                        );
                                    });
                                });

                            ui.add_space(12.0);

                            egui::ScrollArea::vertical()
                                .id_salt("settings_nav_scroll")
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(ui.available_width());
                                        if [
                                            SettingsSection::General,
                                            SettingsSection::Appearance,
                                            SettingsSection::Shortcuts,
                                            SettingsSection::Notifications,
                                        ]
                                        .iter()
                                        .any(|s| s.matches_query(&q))
                                        {
                                            nav_group_header(ui, "PREFERENCIAS", &p);
                                            nav_item(ui, app, SettingsSection::General, "General", &q, &p, draw_gear_icon);
                                            nav_item(ui, app, SettingsSection::Appearance, "Aspecto", &q, &p, draw_grid_icon);
                                            nav_item(
                                                ui,
                                                app,
                                                SettingsSection::Shortcuts,
                                                "Combinaciones de teclas",
                                                &q,
                                                &p,
                                                draw_bolt_icon,
                                            );
                                            nav_item(
                                                ui,
                                                app,
                                                SettingsSection::Notifications,
                                                "Notificaciones",
                                                &q,
                                                &p,
                                                draw_clock_icon,
                                            );
                                            ui.add_space(12.0);
                                        }

                                        if [
                                            SettingsSection::Models,
                                            SettingsSection::Usage,
                                            SettingsSection::Permissions,
                                        ]
                                        .iter()
                                        .any(|s| s.matches_query(&q))
                                        {
                                            nav_group_header(ui, "AGENTE", &p);
                                            nav_item(ui, app, SettingsSection::Models, "Modelos", &q, &p, draw_bolt_icon);
                                            nav_item(ui, app, SettingsSection::Usage, "Uso", &q, &p, draw_clock_icon);
                                            nav_item(ui, app, SettingsSection::Permissions, "Permisos", &q, &p, |pt, r, c| draw_shield_icon(pt, r, c, false));
                                            ui.add_space(12.0);
                                        }

                                        if SettingsSection::Environments.matches_query(&q) {
                                            nav_group_header(ui, "SISTEMA", &p);
                                            nav_item(
                                                ui,
                                                app,
                                                SettingsSection::Environments,
                                                "Entornos",
                                                &q,
                                                &p,
                                                draw_folder_icon,
                                            );
                                            ui.add_space(12.0);
                                        }

                                        nav_group_header(ui, "PROYECTOS", &p);
                                        let active_pid = app.state.active_project_id.clone();
                                        let mut switch_proj: Option<(String, String)> = None;
                                        for proj in app.state.projects.iter().take(4) {
                                            let is_active = active_pid.as_deref() == Some(proj.id.as_str());
                                            ui.horizontal(|ui| {
                                                let r = paint_icon_box(ui, 12.0);
                                                draw_folder_icon(
                                                    ui.painter(),
                                                    r,
                                                    if is_active { p.accent } else { p.text_muted },
                                                );
                                                if ui
                                                    .selectable_label(
                                                        is_active,
                                                        RichText::new(&proj.name)
                                                            .size(12.0)
                                                            .color(if is_active { p.text_primary } else { p.text_muted }),
                                                    )
                                                    .clicked()
                                                {
                                                    switch_proj = Some((proj.id.clone(), proj.path.clone()));
                                                }
                                            });
                                        }
                                        if let Some((pid, path)) = switch_proj {
                                            app.state.active_project_id = Some(pid);
                                            app.state.workspace = path.clone();
                                            app.current_dir = std::path::PathBuf::from(path);
                                            app.refresh_dir();
                                            app.refresh_customizations();
                                            app.persist();
                                        }
                                        ui.add_space(2.0);
                                        if ui
                                            .link(RichText::new("Mostrar todos").size(11.5).color(p.text_muted))
                                            .clicked()
                                        {
                                            app.settings_section = SettingsSection::Environments;
                                        }
                                    });
                                });
                        });
                    });
            },
        );

        ui.add_space(gap);

        // Right settings content panel — fills remaining width cleanly with vertical scroll
        ui.allocate_ui_with_layout(
            Vec2::new(content_w, total_h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("settings_content_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let inner_w = (ui.available_width() - 12.0).max(240.0).min(820.0);
                        ui.vertical(|ui| {
                            ui.set_max_width(inner_w);
                            ui.set_width(inner_w);
                            match app.settings_section {
                                SettingsSection::General => render_general_section(app, ui, &p),
                                SettingsSection::Appearance => render_appearance_section(app, ui, &p),
                                SettingsSection::Shortcuts => render_shortcuts_section(app, ui, &p),
                                SettingsSection::Notifications => render_notifications_section(app, ui, &p),
                                SettingsSection::Models => render_models_section(app, ui, &p),
                                SettingsSection::Usage => render_usage_section(app, ui, &p),
                                SettingsSection::Permissions => render_permissions_section(app, ui, &p),
                                SettingsSection::Environments => {
                                    section_header(
                                        ui,
                                        &p,
                                        "Entornos",
                                        "Administra proyectos, rutas de trabajo y overrides de seguridad por repositorio.",
                                    );
                                    render_environments_inner(app, ui, &p);
                                }
                            }
                            ui.add_space(28.0);
                        });
                    });
            },
        );
    });
}

fn nav_group_header(ui: &mut egui::Ui, label: &str, p: &Palette) {
    ui.label(
        RichText::new(label)
            .size(10.0)
            .strong()
            .color(p.text_muted),
    );
    ui.add_space(4.0);
}

fn nav_item(
    ui: &mut egui::Ui,
    app: &mut OrbitApp,
    target: SettingsSection,
    label: &str,
    query: &str,
    p: &Palette,
    icon_fn: fn(&egui::Painter, egui::Rect, Color32),
) {
    if !target.matches_query(query) {
        return;
    }
    let selected = app.settings_section == target;
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, Rounding::same(7.0), p.bg_elevated);
    } else if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            Rounding::same(7.0),
            Color32::from_rgba_unmultiplied(p.bg_elevated.r(), p.bg_elevated.g(), p.bg_elevated.b(), 140),
        );
    }
    let icon_rect = egui::Rect::from_center_size(
        Pos2::new(rect.left() + 14.0, rect.center().y),
        Vec2::splat(13.0),
    );
    let col = if selected { p.text_primary } else { p.text_muted };
    icon_fn(ui.painter(), icon_rect, col);
    ui.painter().text(
        Pos2::new(rect.left() + 28.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.5),
        col,
    );
    if resp.clicked() {
        app.settings_section = target;
    }
}

fn section_header(ui: &mut egui::Ui, p: &Palette, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(22.0).strong().color(p.text_primary));
    ui.add_space(4.0);
    ui.label(RichText::new(subtitle).size(12.5).color(p.text_muted));
    ui.add_space(16.0);
}

fn group_title(ui: &mut egui::Ui, p: &Palette, title: &str) {
    ui.label(RichText::new(title).size(13.5).strong().color(p.text_primary));
    ui.add_space(8.0);
}

fn grouped_card(ui: &mut egui::Ui, p: &Palette, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(16.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn row_divider(ui: &mut egui::Ui, p: &Palette) {
    ui.add_space(8.0);
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [Pos2::new(r.left(), r.top()), Pos2::new(r.right(), r.top())],
        Stroke::new(1.0_f32, p.border),
    );
    ui.add_space(8.0);
}

fn setting_row_with_control(
    ui: &mut egui::Ui,
    p: &Palette,
    title: &str,
    desc: &str,
    control: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width((ui.available_width() - 210.0).max(160.0));
            ui.label(RichText::new(title).size(13.0).strong().color(p.text_primary));
            if !desc.is_empty() {
                ui.label(RichText::new(desc).size(11.5).color(p.text_muted));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
    });
}

pub fn toggle_switch(ui: &mut egui::Ui, on: &mut bool, p: &Palette) -> egui::Response {
    let desired = Vec2::new(38.0, 20.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let bg = if *on { p.green } else { p.bg_elevated };
    let stroke = if *on {
        Stroke::new(1.0_f32, p.green_border)
    } else {
        Stroke::new(1.0_f32, p.border)
    };
    ui.painter().rect_filled(rect, Rounding::same(10.0), bg);
    ui.painter().rect_stroke(rect, Rounding::same(10.0), stroke);
    let knob_x = if *on {
        rect.right() - 10.0
    } else {
        rect.left() + 10.0
    };
    let knob_col = if *on {
        Color32::from_rgb(245, 250, 247)
    } else {
        p.text_muted
    };
    ui.painter()
        .circle_filled(Pos2::new(knob_x, rect.center().y), 7.0, knob_col);
    resp
}

fn segmented_two<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    p: &Palette,
    value: &mut T,
    left: (T, &str),
    right: (T, &str),
) -> bool {
    let mut changed = false;
    egui::Frame::none()
        .fill(p.bg_sidebar)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::same(2.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (opt, lbl) in [left, right] {
                    let active = *value == opt;
                    let btn = egui::Button::new(
                        RichText::new(lbl)
                            .size(11.8)
                            .strong()
                            .color(if active { p.text_primary } else { p.text_muted }),
                    )
                    .fill(if active { p.bg_elevated } else { Color32::TRANSPARENT })
                    .stroke(Stroke::NONE)
                    .rounding(Rounding::same(6.0))
                    .min_size(Vec2::new(62.0, 22.0));
                    if ui.add(btn).clicked() && !active {
                        *value = opt;
                        changed = true;
                    }
                }
            });
        });
    changed
}

fn render_general_section(app: &mut OrbitApp, ui: &mut egui::Ui, p: &Palette) {
    section_header(
        ui,
        p,
        "General",
        "Configura el diseño de la interfaz, la entrada de chat, el comportamiento de la aplicación y los valores predeterminados del espacio de trabajo.",
    );

    group_title(ui, p, "Diseño de la interfaz");
    let card_w = ((ui.available_width() - 12.0) * 0.5).max(160.0);
    ui.horizontal(|ui| {
        for (layout, title, desc) in [
            (
                InterfaceLayout::Knowledge,
                "Trabajo del conocimiento",
                "Interfaz simplificada para investigación, redacción y tareas cotidianas.",
            ),
            (
                InterfaceLayout::Engineering,
                "Ingeniería de software",
                "Interfaz completa para programación, herramientas de desarrollo y gestión de agentes.",
            ),
        ] {
            let active = app.state.interface_layout == layout;
            let frame = egui::Frame::none()
                .fill(if active { p.green_bg } else { p.bg_surface })
                .stroke(Stroke::new(
                    if active { 1.5_f32 } else { 1.0_f32 },
                    if active { p.green_border } else { p.border },
                ))
                .rounding(Rounding::same(10.0))
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width((card_w - 30.0).max(120.0));
                        ui.set_min_height(86.0);
                        let r = paint_icon_box(ui, 15.0);
                        if layout == InterfaceLayout::Knowledge {
                            draw_grid_icon(ui.painter(), r, if active { p.green } else { p.text_muted });
                        } else {
                            draw_bolt_icon(ui.painter(), r, if active { p.green } else { p.text_muted });
                        }
                        ui.add_space(6.0);
                        ui.label(RichText::new(title).size(13.5).strong().color(p.text_primary));
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(desc).size(11.5).color(p.text_muted),
                            )
                            .wrap(),
                        );
                    });
                });
            if ui
                .interact(
                    frame.response.rect,
                    ui.id().with(format!("layout_{title}")),
                    Sense::click(),
                )
                .clicked()
            {
                app.state.interface_layout = layout;
                app.persist();
            }
            if layout == InterfaceLayout::Knowledge {
                ui.add_space(12.0);
            }
        }
    });

    ui.add_space(18.0);
    group_title(ui, p, "Cuadro de entrada");
    grouped_card(ui, p, |ui| {
        setting_row_with_control(
            ui,
            p,
            "Mensajes en cola",
            "Configura cuándo se envían los mensajes de seguimiento.",
            |ui| {
                if segmented_two(
                    ui,
                    p,
                    &mut app.state.shortcuts.queue_mode,
                    (QueueMode::Immediate, "Inmediato"),
                    (QueueMode::Queue, "Poner en cola"),
                ) {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Enviar mensaje",
            "Elige qué tecla envía un mensaje en el cuadro de redacción del chat.",
            |ui| {
                if segmented_two(
                    ui,
                    p,
                    &mut app.state.shortcuts.send_message,
                    (SendShortcut::CtrlEnter, "Ctrl+Intro"),
                    (SendShortcut::Enter, "Intro"),
                ) {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(ui, p, "Ancho del chat (px)", "Ancho máximo de la columna central.", |ui| {
            if ui
                .add(egui::Slider::new(&mut app.state.conversation_width, 640.0..=1280.0).show_value(true))
                .changed()
            {
                app.persist();
            }
        });
    });

    ui.add_space(18.0);
    group_title(ui, p, "Aplicación");
    grouped_card(ui, p, |ui| {
        setting_row_with_control(
            ui,
            p,
            "Evitar la suspensión",
            "Evitar que el ordenador entre en suspensión mientras la aplicación está en ejecución.",
            |ui| {
                if toggle_switch(ui, &mut app.state.prevent_sleep, p).changed() {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Mantener en segundo plano",
            "Mantener tareas programadas y avisos accesibles mientras Orbit está abierto.",
            |ui| {
                if toggle_switch(ui, &mut app.state.keep_in_background, p).changed() {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Búsqueda automática de actualizaciones",
            "Avisar cuando exista una nueva versión compilada en GitHub Releases.",
            |ui| {
                if toggle_switch(ui, &mut app.state.auto_check_updates, p).changed() {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Mostrar barra de telemetría",
            "Muestra tok/s, caché y anillo de contexto debajo del composer.",
            |ui| {
                if toggle_switch(ui, &mut app.state.show_telemetry_bar, p).changed() {
                    app.persist();
                }
            },
        );
    });

    ui.add_space(18.0);
    group_title(ui, p, "Versión");
    grouped_card(ui, p, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Versión de la aplicación").size(13.0).color(p.text_primary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(env!("CARGO_PKG_VERSION"))
                        .size(13.0)
                        .color(p.text_muted),
                );
            });
        });
    });
}

fn render_appearance_section(app: &mut OrbitApp, ui: &mut egui::Ui, p: &Palette) {
    section_header(
        ui,
        p,
        "Aspecto",
        "Personaliza el tema base, fondos espaciales realistas integrados o tus propios archivos (.png, .jpg, .gif, .mp4), transparencia y contraste automático.",
    );

    group_title(ui, p, "Tema base");
    grouped_card(ui, p, |ui| {
        ui.horizontal_wrapped(|ui| {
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
    });

    ui.add_space(16.0);
    group_title(ui, p, "Fondo personalizado / animado");
    grouped_card(ui, p, |ui| {
        ui.horizontal_wrapped(|ui| {
            for kind in BackgroundKind::all() {
                let active = app.state.background.kind.canonical() == *kind;
                let btn = egui::Button::new(
                    RichText::new(kind.label())
                        .size(12.2)
                        .color(if active { p.text_primary } else { p.text_muted }),
                )
                .fill(if active { p.green_bg } else { p.bg_elevated })
                .stroke(Stroke::new(
                    1.0_f32,
                    if active { p.green_border } else { p.border },
                ))
                .rounding(Rounding::same(8.0));
                if ui.add(btn).clicked() {
                    app.state.background.kind = *kind;
                    app.applied_theme = None;
                    app.persist();
                }
            }
        });

        row_divider(ui, p);
        ui.label(
            RichText::new("Imagen, GIF animado o video MP4 local (.png, .jpg, .jpeg, .gif, .mp4, .webm, .mov) — también puedes arrastrar el archivo a la ventana:")
                .size(11.5)
                .color(p.text_muted),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let edited = ui
                .add(
                    egui::TextEdit::singleline(&mut app.state.background.path)
                        .hint_text("C:\\ruta\\mi_fondo.mp4, .gif o .png")
                        .desired_width((ui.available_width() - 210.0).max(160.0)),
                )
                .changed();
            if edited {
                app.state.background.kind = BackgroundKind::CustomImage;
            }
            if ui.button("Examinar...").clicked() {
                if let Some(chosen) = browse_background_file() {
                    app.state.background.path = chosen;
                    app.state.background.kind = BackgroundKind::CustomImage;
                    app.background_engine.force_reload();
                    app.applied_theme = None;
                    app.persist();
                } else {
                    app.status_text = "Pega la ruta o arrastra una imagen, GIF o MP4 a la ventana".to_string();
                }
            }
            if ui.button("Aplicar").clicked() {
                if !app.state.background.path.trim().is_empty() {
                    app.state.background.kind = BackgroundKind::CustomImage;
                }
                app.background_engine.force_reload();
                app.applied_theme = None;
                app.persist();
            }
            if ui.small_button("Quitar").clicked() {
                app.state.background.kind = BackgroundKind::None;
                app.state.background.path.clear();
                app.background_engine.force_reload();
                app.applied_theme = None;
                app.persist();
            }
        });

        ui.add_space(4.0);
        let status_lbl = app.background_engine.status_label(&app.state.background);
        let status_col = if app.background_engine.load_error.is_some() {
            p.red
        } else {
            p.green
        };
        ui.label(RichText::new(status_lbl).size(11.2).color(status_col));

        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Adaptar color de texto automáticamente",
            "Ajusta texto claro u oscuro según la luminosidad del fondo para mantener buena lectura.",
            |ui| {
                if toggle_switch(ui, &mut app.state.background.auto_text_color, p).changed() {
                    app.applied_theme = None;
                    app.persist();
                }
            },
        );
        if app.state.background.kind != BackgroundKind::None {
            let ratio = contrast_ratio(p.text_primary, p.bg_surface);
            let tone = if p.is_light { "Texto oscuro" } else { "Texto claro" };
            let eff_luma = app
                .background_engine
                .effective_luminance(&app.state.background, p.is_light)
                .unwrap_or(0.0);
            ui.label(
                RichText::new(format!(
                    "Adaptación activa: {tone} · luminancia fondo {:.0}% · contraste tarjetas {:.1}:1",
                    eff_luma * 100.0,
                    ratio
                ))
                .size(11.0)
                .color(p.text_muted),
            );
        }

        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Animaciones activas",
            "Activa movimiento continuo, paralaje con el mouse y efectos interactivos al hacer clic en cualquier fondo.",
            |ui| {
                if toggle_switch(ui, &mut app.state.background.animation_enabled, p).changed() {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Reducir animaciones",
            "Desactiva partículas flotantes y transiciones rápidas en el selector de modelos y razonamiento.",
            |ui| {
                if toggle_switch(ui, &mut app.state.reduced_motion, p).changed() {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Transparencia barra de chats",
            "Deja entrever el fondo detrás del panel lateral de conversaciones.",
            |ui| {
                if ui
                    .add(egui::Slider::new(&mut app.state.background.sidebar_opacity, 0.20..=1.0).text("opacidad"))
                    .changed()
                {
                    app.applied_theme = None;
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Transparencia de tarjetas",
            "Opacidad de mensajes, composer y cajas de ajustes sobre el fondo.",
            |ui| {
                if ui
                    .add(egui::Slider::new(&mut app.state.background.card_opacity, 0.35..=1.0).text("opacidad"))
                    .changed()
                {
                    app.applied_theme = None;
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Oscurecido del fondo",
            "Velo protector para mejorar el contraste en fondos muy llamativos.",
            |ui| {
                if ui
                    .add(egui::Slider::new(&mut app.state.background.dim_opacity, 0.0..=0.85).text("velo"))
                    .changed()
                {
                    app.applied_theme = None;
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Velocidad de animación",
            "Controla el ritmo de los GIFs y fondos procedurales.",
            |ui| {
                if ui
                    .add(egui::Slider::new(&mut app.state.background.animation_speed, 0.2..=2.5).text("x"))
                    .changed()
                {
                    app.persist();
                }
            },
        );
    });
}

fn render_shortcuts_section(app: &mut OrbitApp, ui: &mut egui::Ui, p: &Palette) {
    section_header(
        ui,
        p,
        "Combinaciones de teclas",
        "Personaliza cómo envías mensajes y qué atajos controlan la navegación de Orbit.",
    );

    group_title(ui, p, "Envío en el chat");
    grouped_card(ui, p, |ui| {
        setting_row_with_control(
            ui,
            p,
            "Enviar mensaje",
            if app.state.shortcuts.send_message == SendShortcut::Enter {
                "Intro envía el mensaje · Shift+Intro inserta un salto de línea."
            } else {
                "Ctrl+Intro envía el mensaje · Intro inserta un salto de línea."
            },
            |ui| {
                if segmented_two(
                    ui,
                    p,
                    &mut app.state.shortcuts.send_message,
                    (SendShortcut::CtrlEnter, "Ctrl+Intro"),
                    (SendShortcut::Enter, "Intro"),
                ) {
                    app.persist();
                }
            },
        );
    });

    ui.add_space(16.0);
    group_title(ui, p, "Navegación rápida");
    grouped_card(ui, p, |ui| {
        let mut changed = false;
        changed |= shortcut_key_row(ui, p, "Nueva conversación", "Ctrl +", &mut app.state.shortcuts.new_chat_key);
        row_divider(ui, p);
        changed |= shortcut_key_row(
            ui,
            p,
            "Mostrar / ocultar panel derecho",
            "Ctrl +",
            &mut app.state.shortcuts.toggle_panel_key,
        );
        row_divider(ui, p);
        changed |= shortcut_key_row(
            ui,
            p,
            "Abrir Ajustes",
            "Ctrl +",
            &mut app.state.shortcuts.open_settings_key,
        );
        row_divider(ui, p);
        changed |= shortcut_key_row(
            ui,
            p,
            "Abrir Plugins / MCP",
            "Ctrl + Shift +",
            &mut app.state.shortcuts.open_plugins_key,
        );
        row_divider(ui, p);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Esc cierra cualquier menú desplegable abierto.")
                    .size(11.5)
                    .color(p.text_muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Restablecer atajos").clicked() {
                    app.state.shortcuts = ShortcutConfig::default();
                    changed = true;
                }
            });
        });
        if changed {
            app.persist();
        }
    });
}

fn shortcut_key_row(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    modifier: &str,
    key_buf: &mut String,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(13.0).color(p.text_primary));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(key_buf)
                    .desired_width(42.0)
                    .horizontal_align(egui::Align::Center),
            );
            if resp.changed() {
                let first = key_buf.trim().chars().next().map(|c| c.to_ascii_uppercase().to_string());
                if let Some(ch) = first {
                    *key_buf = ch;
                }
                changed = true;
            }
            ui.label(RichText::new(modifier).size(12.0).color(p.text_muted));
        });
    });
    changed
}

fn render_notifications_section(app: &mut OrbitApp, ui: &mut egui::Ui, p: &Palette) {
    section_header(
        ui,
        p,
        "Notificaciones",
        "Controla los avisos dentro de la aplicación cuando el agente o las tareas programadas finalizan.",
    );
    grouped_card(ui, p, |ui| {
        setting_row_with_control(
            ui,
            p,
            "Notificaciones al completar tareas",
            "Muestra avisos en la barra superior cuando termina un turno o tarea programada.",
            |ui| {
                if toggle_switch(ui, &mut app.state.notifications_enabled, p).changed() {
                    app.persist();
                }
            },
        );
    });
}

fn render_models_section(app: &mut OrbitApp, ui: &mut egui::Ui, p: &Palette) {
    section_header(
        ui,
        p,
        "Modelos",
        "Configura tu proveedor de IA, API key, streaming SSE y parámetros de generación.",
    );
    grouped_card(ui, p, |ui| {
        setting_row_with_control(
            ui,
            p,
            "Estilo del selector de modelos",
            "Elige entre el menú clásico o la consola interactiva de tabla periódica (PRISM-118) para Gemini.",
            |ui| {
                if segmented_two(
                    ui,
                    p,
                    &mut app.state.model_selector_style,
                    (ModelSelectorStyle::Classic, "Clásico"),
                    (ModelSelectorStyle::PeriodicTable, "Tabla periódica"),
                ) {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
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
        row_divider(ui, p);
        ui.label(RichText::new("Base URL").size(12.0).color(p.text_muted));
        ui.add(egui::TextEdit::singleline(&mut app.state.provider.base_url).desired_width(f32::INFINITY));
        ui.add_space(6.0);
        ui.label(RichText::new("Modelo").size(12.0).color(p.text_muted));
        ui.add(egui::TextEdit::singleline(&mut app.state.provider.model).desired_width(f32::INFINITY));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for preset in app.state.provider.kind.suggested_models() {
                let is_sel = app.state.provider.model == *preset;
                if ui.selectable_label(is_sel, *preset).clicked() {
                    app.state.provider.model = (*preset).to_string();
                }
            }
        });
        row_divider(ui, p);
        ui.label(RichText::new("API Key (no necesaria para Ollama local)").size(12.0).color(p.text_muted));
        ui.add(
            egui::TextEdit::singleline(&mut app.state.provider.api_key)
                .password(true)
                .desired_width(f32::INFINITY),
        );
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Streaming SSE en vivo",
            "Recibe tokens incrementalmente en Gemini.",
            |ui| {
                if toggle_switch(ui, &mut app.state.provider.streaming, p).changed() {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(ui, p, "Temperatura", "Controla la creatividad de las respuestas.", |ui| {
            ui.add(egui::Slider::new(&mut app.state.provider.temperature, 0.0..=1.5));
        });
        row_divider(ui, p);
        setting_row_with_control(ui, p, "Máx. rondas de herramientas", "Límite de llamadas consecutivas por turno.", |ui| {
            ui.add(egui::Slider::new(&mut app.state.provider.max_tool_rounds, 1..=25));
        });
    });
    ui.add_space(10.0);
    if ui.button(RichText::new("Guardar proveedor").strong()).clicked() {
        app.persist();
        app.status_text = "Configuración guardada".to_string();
    }
}

fn render_usage_section(app: &OrbitApp, ui: &mut egui::Ui, p: &Palette) {
    section_header(
        ui,
        p,
        "Uso",
        "Resumen de tokens, caché y velocidad de la conversación activa.",
    );
    let m = &app.active_session().metrics;
    grouped_card(ui, p, |ui| {
        ui.horizontal(|ui| {
            ui.label("Velocidad actual:");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{:.1} tok/s", m.tokens_per_sec))
                        .strong()
                        .color(p.accent),
                );
            });
        });
        row_divider(ui, p);
        ui.horizontal(|ui| {
            ui.label("Caché de contexto:");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{:.1}%", m.cache_hit_pct))
                        .strong()
                        .color(p.green),
                );
            });
        });
        row_divider(ui, p);
        ui.horizontal(|ui| {
            ui.label("Tokens de entrada / salida:");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("{} / {}", m.prompt_tokens, m.output_tokens));
            });
        });
        row_divider(ui, p);
        ui.horizontal(|ui| {
            ui.label("Ventana usada:");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!(
                    "{:.1}% ({} / {})",
                    m.context_pct, m.prompt_tokens, m.context_window
                ));
            });
        });
    });
}

fn render_permissions_section(app: &mut OrbitApp, ui: &mut egui::Ui, p: &Palette) {
    section_header(
        ui,
        p,
        "Permisos",
        "Define la política global de ejecución de herramientas, sandbox, acceso a red y listas de comandos.",
    );
    grouped_card(ui, p, |ui| {
        ui.label(RichText::new("Tool Execution Policy").size(13.0).strong().color(p.text_primary));
        ui.add_space(6.0);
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
        row_divider(ui, p);
        setting_row_with_control(
            ui,
            p,
            "Activar Sandbox de comandos",
            "Restringe cwd, limpia secretos de entorno y aplica denylist y timeout.",
            |ui| {
                if toggle_switch(ui, &mut app.state.security.sandbox_enabled, p).changed() {
                    app.persist();
                }
            },
        );
        row_divider(ui, p);
        setting_row_with_control(ui, p, "Timeout comandos (s)", "Tiempo máximo de ejecución.", |ui| {
            ui.add(egui::Slider::new(&mut app.state.security.command_timeout_secs, 5..=300));
        });
        row_divider(ui, p);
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
        ui.add_space(4.0);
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
        row_divider(ui, p);
        ui.label(RichText::new("Command Allowlist (un prefijo por línea)").size(12.0).color(p.text_muted));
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
        ui.add_space(6.0);
        ui.label(RichText::new("Command Denylist (un patrón por línea)").size(12.0).color(p.text_muted));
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
    if ui.button(RichText::new("Guardar permisos").strong()).clicked() {
        app.persist();
        app.status_text = "Permisos guardados".to_string();
    }
}

fn render_environments_inner(app: &mut OrbitApp, ui: &mut egui::Ui, p: &Palette) {
    grouped_card(ui, p, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label("Nombre:");
            ui.add(egui::TextEdit::singleline(&mut app.new_project_name).desired_width(140.0));
            ui.label("Ruta:");
            ui.add(egui::TextEdit::singleline(&mut app.new_project_path).desired_width(260.0));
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
                if is_active { p.green_border } else { p.border },
            ))
            .rounding(Rounding::same(10.0))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&proj.name).strong().size(13.5).color(p.text_primary));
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
