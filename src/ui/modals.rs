use eframe::egui::{self, Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};

use crate::icons::{
    draw_bolt_icon, draw_check_icon, draw_claude_starburst, draw_gemini_sparkle, draw_model_ring,
    draw_shield_icon, paint_icon_box,
};
use crate::types::{catalog_models, PermissionMode, ProviderKind, ThinkingLevel};
use crate::ui::OrbitApp;

pub fn render_model_menu(app: &mut OrbitApp, ctx: &egui::Context) {
    if !app.show_model_menu {
        return;
    }
    // Feature 6: Interactive Periodic Table selector when Gemini API is active
    if app.state.provider.kind == ProviderKind::Gemini {
        crate::ui::periodic_selector::render_gemini_periodic_menu(app, ctx);
        return;
    }

    let p = app.palette();
    let active_provider = app.state.provider.kind;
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
        .default_width(350.0)
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(-160.0, -48.0))
        .show(ctx, |ui| {
            ui.set_min_width(338.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Modelos · {}", active_provider.label()))
                        .size(13.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("×").clicked() {
                        close_menu = true;
                    }
                    let fetching = app.model_fetch_rx.is_some();
                    if ui
                        .add_enabled(!fetching, egui::Button::new(if fetching { "…" } else { "Actualizar" }).small())
                        .clicked()
                    {
                        trigger_refresh = true;
                    }
                });
            });
            ui.add_space(6.0);

            // Feature 5: Strictly display ONLY models belonging to the active provider API
            let filtered_models: Vec<_> = catalog_models()
                .iter()
                .filter(|opt| opt.provider == active_provider)
                .collect();

            egui::ScrollArea::vertical().id_salt("model_list_scroll").max_height(280.0).show(ui, |ui| {
                if filtered_models.is_empty() && app.fetched_models.is_empty() {
                    ui.label(
                        RichText::new("Pulsa \"Actualizar\" para detectar modelos de esta API.")
                            .size(11.5)
                            .color(p.text_muted),
                    );
                }
                for opt in &filtered_models {
                    let is_active =
                        app.state.provider.model == opt.id && app.state.provider.kind == opt.provider;
                    let frame_resp = egui::Frame::none()
                        .fill(if is_active { p.green_bg } else { Color32::TRANSPARENT })
                        .stroke(if is_active {
                            Stroke::new(1.2_f32, p.green_border)
                        } else {
                            Stroke::NONE
                        })
                        .rounding(Rounding::same(8.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 6.5))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                if !opt.is_orchestrator {
                                    let r = paint_icon_box(ui, 15.0);
                                    match opt.provider {
                                        ProviderKind::Gemini => draw_gemini_sparkle(ui.painter(), r, p.accent),
                                        ProviderKind::Anthropic => draw_claude_starburst(
                                            ui.painter(),
                                            r,
                                            Color32::from_rgb(232, 138, 102),
                                        ),
                                        _ => draw_model_ring(ui.painter(), r, Color32::from_rgb(168, 185, 220)),
                                    }
                                } else {
                                    ui.add_space(19.0);
                                }
                                ui.label(RichText::new(opt.display_name).size(13.0).color(p.text_primary));
                                if !opt.is_orchestrator {
                                    let lvl = if is_active {
                                        app.state.provider.thinking_level.label()
                                    } else {
                                        opt.default_thinking.label()
                                    };
                                    ui.label(RichText::new(lvl).size(12.2).strong().color(p.green));
                                }
                                if opt.is_new {
                                    egui::Frame::none()
                                        .fill(p.bg_elevated)
                                        .stroke(Stroke::new(1.0_f32, p.border))
                                        .rounding(Rounding::same(10.0))
                                        .inner_margin(egui::Margin::symmetric(6.0, 1.0))
                                        .show(ui, |ui| {
                                            ui.label(RichText::new("Nuevo").size(10.2).color(p.text_muted));
                                        });
                                }
                                if is_active {
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let chk = paint_icon_box(ui, 13.0);
                                        draw_check_icon(ui.painter(), chk, p.green);
                                    });
                                }
                            });
                        });

                    let click = ui.interact(frame_resp.response.rect, ui.id().with(opt.id), Sense::click());
                    if click.hovered() && !is_active {
                        ui.painter().rect_stroke(
                            frame_resp.response.rect,
                            Rounding::same(8.0),
                            Stroke::new(1.0_f32, p.border),
                        );
                    }
                    if click.clicked() {
                        let next_lvl = if is_active { None } else { Some(opt.default_thinking) };
                        selected_choice = Some((opt.provider, opt.id.to_string(), next_lvl));
                    }
                }

                let extras: Vec<String> = app
                    .fetched_models
                    .iter()
                    .filter(|id| !catalog_models().iter().any(|m| m.id == id.as_str()))
                    .cloned()
                    .collect();
                if !extras.is_empty() {
                    ui.add_space(6.0);
                    ui.separator();
                    ui.label(RichText::new("Detectados en tu API").size(11.0).color(p.text_muted));
                    for id in extras {
                        if ui.selectable_label(app.state.provider.model == id, &id).clicked() {
                            selected_choice = Some((app.state.provider.kind, id, None));
                        }
                    }
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Nivel de razonamiento").size(12.5).strong().color(p.text_primary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(app.state.provider.thinking_level.label())
                            .size(12.5)
                            .strong()
                            .color(p.accent),
                    );
                });
            });
            ui.add_space(4.0);
            let old_lvl = app.state.provider.thinking_level;
            render_reasoning_slider(app, ui);
            if app.state.provider.thinking_level != old_lvl {
                app.persist();
            }

            ui.add_space(8.0);
            ui.separator();
            if ui
                .add(
                    egui::Button::new(RichText::new("Ver uso").size(12.5).color(p.text_primary))
                        .fill(Color32::TRANSPARENT)
                        .min_size(Vec2::new(ui.available_width(), 24.0)),
                )
                .clicked()
            {
                open_usage = true;
            }
        });

    if let Some((prov, id, lvl)) = selected_choice {
        if app.state.provider.kind != prov {
            app.state.provider.kind = prov;
            app.state.provider.base_url = prov.default_base_url().to_string();
        }
        app.state.provider.model = id;
        if let Some(l) = lvl {
            app.state.provider.thinking_level = l;
        }
        app.persist();
        app.show_model_menu = false;
    }
    if trigger_refresh {
        app.trigger_model_fetch();
    }
    if open_usage {
        app.show_usage_window = true;
        app.show_model_menu = false;
    }
    if close_menu {
        app.show_model_menu = false;
    }
}

fn render_reasoning_slider(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let desired = Vec2::new(ui.available_width(), 34.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click_and_drag());
    let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width() - 6.0, 26.0));
    let radius = track.height() * 0.5;
    let step_count = 3.0_f32;

    if (response.clicked() || response.dragged()) && response.interact_pointer_pos().is_some() {
        let px = response.interact_pointer_pos().unwrap().x;
        let t = ((px - (track.left() + radius)) / (track.width() - track.height())).clamp(0.0, 1.0);
        app.state.provider.thinking_level = ThinkingLevel::from_index((t * step_count).round() as usize);
    }

    let painter = ui.painter();
    let active_idx = app.state.provider.thinking_level.index();
    let frac = active_idx as f32 / step_count;
    let thumb_x = track.left() + radius + frac * (track.width() - track.height());

    painter.rect_filled(track, Rounding::same(radius), p.bg_sidebar);
    painter.rect_stroke(track, Rounding::same(radius), Stroke::new(1.0_f32, p.border));

    let fill_right = (thumb_x + 4.0).min(track.right());
    let steps = 20;
    let total_w = (fill_right - track.left()).max(0.0);
    if total_w > 4.0 {
        let seg_w = total_w / steps as f32;
        for i in 0..steps {
            let u = i as f32 / steps as f32;
            let seg = Rect::from_min_max(
                Pos2::new(track.left() + i as f32 * seg_w, track.top() + 1.0),
                Pos2::new(track.left() + (i + 1) as f32 * seg_w + 0.5, track.bottom() - 1.0),
            );
            let rnd = if i == 0 {
                Rounding { nw: radius, sw: radius, ne: 0.0, se: 0.0 }
            } else if i == steps - 1 {
                Rounding { nw: 0.0, sw: 0.0, ne: radius, se: radius }
            } else {
                Rounding::ZERO
            };
            painter.rect_filled(
                seg,
                rnd,
                Color32::from_rgb(
                    (20.0 + u * 78.0) as u8,
                    (212.0 - u * 54.0) as u8,
                    (196.0 + u * 59.0) as u8,
                ),
            );
        }
    }

    for i in 0..=3 {
        let dx = track.left() + radius + (i as f32 / step_count) * (track.width() - track.height());
        if i > active_idx {
            painter.circle_filled(Pos2::new(dx, track.center().y), 2.0, p.text_muted);
        }
    }

    painter.circle_filled(
        Pos2::new(thumb_x, track.center().y),
        radius + 1.5,
        Color32::from_rgba_unmultiplied(110, 175, 255, 90),
    );
    painter.circle_filled(
        Pos2::new(thumb_x, track.center().y),
        radius - 1.5,
        Color32::from_rgb(236, 242, 255),
    );
}

pub fn render_permissions_menu(app: &mut OrbitApp, ctx: &egui::Context) {
    if !app.show_permissions_menu {
        return;
    }
    let p = app.palette();
    let mut chosen = None;
    let mut close_menu = false;
    let active_mode = app.state.effective_tool_policy();
    let global_mode = app.state.security.tool_policy;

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
        .default_width(345.0)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-28.0, -48.0))
        .show(ctx, |ui| {
            ui.set_min_width(330.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Permisos").size(12.5).strong().color(p.text_muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("×").clicked() {
                        close_menu = true;
                    }
                });
            });
            ui.add_space(6.0);

            for mode in PermissionMode::all() {
                let is_active = active_mode == *mode;
                let frame_resp = egui::Frame::none()
                    .fill(if is_active { p.bg_elevated } else { Color32::TRANSPARENT })
                    .stroke(if is_active { Stroke::new(1.0_f32, p.border) } else { Stroke::NONE })
                    .rounding(Rounding::same(8.0))
                    .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let r = paint_icon_box(ui, 16.0);
                            match mode {
                                PermissionMode::AskReview => draw_shield_icon(ui.painter(), r, p.text_muted, false),
                                PermissionMode::Default => draw_shield_icon(ui.painter(), r, p.text_muted, true),
                                PermissionMode::ProceedInSandbox => draw_shield_icon(ui.painter(), r, p.accent, false),
                                PermissionMode::Turbo => draw_bolt_icon(ui.painter(), r, p.red),
                            }
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(mode.label()).strong().size(12.8).color(p.text_primary));
                                    if global_mode == *mode {
                                        egui::Frame::none()
                                            .fill(p.bg_surface)
                                            .stroke(Stroke::new(1.0_f32, p.border))
                                            .rounding(Rounding::same(10.0))
                                            .inner_margin(egui::Margin::symmetric(6.0, 1.0))
                                            .show(ui, |ui| {
                                                ui.label(RichText::new("De los ajustes").size(10.0).color(p.text_muted));
                                            });
                                    }
                                });
                                ui.label(RichText::new(mode.description()).size(11.2).color(p.text_muted));
                            });
                            if is_active {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let chk = paint_icon_box(ui, 13.0);
                                    draw_check_icon(ui.painter(), chk, p.text_primary);
                                });
                            }
                        });
                    });

                let click = ui.interact(frame_resp.response.rect, ui.id().with(mode.label()), Sense::click());
                if click.clicked() {
                    chosen = Some(*mode);
                }
            }
        });

    if let Some(m) = chosen {
        if let Some(proj) = app.state.active_project_mut() {
            proj.overrides.tool_policy = Some(m);
        } else {
            app.state.security.tool_policy = m;
        }
        app.persist();
        app.show_permissions_menu = false;
    }
    if close_menu {
        app.show_permissions_menu = false;
    }
}

pub fn render_usage_window(app: &mut OrbitApp, ctx: &egui::Context) {
    if !app.show_usage_window {
        return;
    }
    let mut open = app.show_usage_window;
    let m = app.active_session().metrics.clone();
    let msgs = app.active_session().messages.len();
    let tools = app.active_session().tool_log.len();

    egui::Window::new("Uso y Telemetría")
        .open(&mut open)
        .resizable(false)
        .default_width(320.0)
        .show(ctx, |ui| {
            ui.label(RichText::new(format!("Proveedor: {}", app.state.provider.kind.label())).strong());
            ui.label(format!("Modelo: {}", app.state.provider.model));
            ui.label(format!("Razonamiento: {}", app.state.provider.thinking_level.label()));
            ui.separator();
            ui.label(format!("Velocidad: {:.1} tok/s", m.tokens_per_sec));
            ui.label(format!("Caché hit: {:.1}% ({} / {})", m.cache_hit_pct, m.cached_tokens, m.prompt_tokens));
            ui.label(format!("Contexto: {:.1}% (ventana {})", m.context_pct, m.context_window));
            ui.separator();
            ui.label(format!("Mensajes: {msgs} · Tools: {tools}"));
        });
    if !open {
        app.show_usage_window = false;
    }
}

pub fn render_question_modal(app: &mut OrbitApp, ctx: &egui::Context) {
    let Some(req) = app.pending_question.clone() else {
        return;
    };
    let mut submit_answer: Option<Option<String>> = None;

    egui::Window::new("Orbit pregunta")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(420.0)
        .show(ctx, |ui| {
            ui.label(RichText::new(&req.question).strong().size(13.5));
            ui.add_space(6.0);
            for opt in &req.options {
                if ui.selectable_label(app.question_selected.contains(opt), opt).clicked() {
                    if req.allow_multi {
                        if let Some(pos) = app.question_selected.iter().position(|x| x == opt) {
                            app.question_selected.remove(pos);
                        } else {
                            app.question_selected.push(opt.clone());
                        }
                    } else {
                        app.question_selected = vec![opt.clone()];
                    }
                }
            }
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut app.question_custom_input)
                    .hint_text("O escribe tu propia respuesta...")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Omitir").clicked() {
                    submit_answer = Some(None);
                }
                if ui.button(RichText::new("Enviar respuesta").strong()).clicked() {
                    let mut parts = app.question_selected.clone();
                    if !app.question_custom_input.trim().is_empty() {
                        parts.push(app.question_custom_input.trim().to_string());
                    }
                    submit_answer = Some(Some(parts.join(", ")));
                }
            });
        });

    if let Some(ans) = submit_answer {
        if let Some(q) = app.pending_question.take() {
            let _ = q.reply_tx.send(ans);
        }
        app.question_selected.clear();
        app.question_custom_input.clear();
    }
}
