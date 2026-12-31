use std::f32::consts::TAU;

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};

use crate::icons::{
    draw_bolt_icon, draw_check_icon, draw_claude_starburst, draw_gemini_sparkle, draw_model_ring,
    draw_shield_icon, paint_icon_box,
};
use crate::types::{
    catalog_models, ModelSelectorStyle, PermissionMode, ProviderKind, ThinkingLevel,
};
use crate::ui::OrbitApp;

pub fn render_model_menu(app: &mut OrbitApp, ctx: &egui::Context) {
    if !app.show_model_menu {
        return;
    }
    // Interactive PRISM-118 Periodic Table selector when Gemini API is active and enabled in Settings
    if app.state.provider.kind == ProviderKind::Gemini
        && app.state.model_selector_style == ModelSelectorStyle::PeriodicTable
    {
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
            ui.add_space(6.0);

            let old_lvl = app.state.provider.thinking_level;
            let reduced = app.state.reduced_motion;
            let slider_border = if old_lvl == ThinkingLevel::Extra {
                Color32::from_rgba_unmultiplied(90, 156, 250, 72)
            } else {
                Color32::from_rgba_unmultiplied(44, 52, 68, 120)
            };
            egui::Frame::none()
                .fill(Color32::from_rgb(13, 16, 22))
                .stroke(Stroke::new(1.0_f32, slider_border))
                .rounding(Rounding::same(10.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Nivel de razonamiento")
                                .size(12.2)
                                .color(Color32::from_rgb(232, 238, 248)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let lbl_text = if old_lvl == ThinkingLevel::Extra {
                                "Extra High"
                            } else {
                                old_lvl.label()
                            };
                            ui.label(
                                RichText::new(lbl_text)
                                    .size(12.2)
                                    .strong()
                                    .color(Color32::from_rgb(122, 178, 255)),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    render_reasoning_particle_slider(
                        ui,
                        &mut app.state.provider.thinking_level,
                        reduced,
                        "classic_reasoning_slider",
                    );
                });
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

fn slider_hash(mut n: u32) -> f32 {
    n = n.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((n >> ((n >> 28).wrapping_add(4))) ^ n).wrapping_mul(277_803_737);
    let out = (word >> 22) ^ word;
    (out as f32) / (u32::MAX as f32)
}

/// Luminous emerald -> periwinkle-blue -> cyan reasoning effort slider with floating glowing particles
/// matching the reference captures (`Low`, `Medium`, `High`, `Extra High`).
pub(crate) fn render_reasoning_particle_slider(
    ui: &mut egui::Ui,
    level: &mut ThinkingLevel,
    reduced_motion: bool,
    id_salt: &str,
) {
    let desired = Vec2::new(ui.available_width(), 32.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click_and_drag());
    let track = Rect::from_center_size(rect.center(), Vec2::new((rect.width() - 4.0).max(60.0), 24.0));
    let radius = track.height() * 0.5;
    let step_count = 3.0_f32;

    if (response.clicked() || response.dragged()) && response.interact_pointer_pos().is_some() {
        let px = response.interact_pointer_pos().unwrap().x;
        let t = ((px - (track.left() + radius)) / (track.width() - track.height()).max(1.0))
            .clamp(0.0, 1.0);
        *level = ThinkingLevel::from_index((t * step_count).round() as usize);
    }

    let ctx = ui.ctx();
    let active_idx = level.index();
    let target_frac = active_idx as f32 / step_count;
    let frac = if reduced_motion {
        target_frac
    } else {
        ctx.animate_value_with_time(ui.id().with((id_salt, "frac")), target_frac, 0.28)
    };
    let time = if reduced_motion {
        0.0
    } else {
        ctx.input(|i| i.time as f32)
    };

    let thumb_x = track.left() + radius + frac * (track.width() - track.height()).max(0.0);
    let painter = ui.painter();

    // Soft blue outer glow around filled track scaled by effort
    if frac > 0.02 {
        let glow_rect = Rect::from_min_max(
            Pos2::new(track.left() - 2.0, track.top() - 2.0),
            Pos2::new((thumb_x + radius + 2.0).min(track.right() + 2.0), track.bottom() + 2.0),
        );
        painter.rect_filled(
            glow_rect,
            Rounding::same(radius + 2.0),
            Color32::from_rgba_unmultiplied(64, 178, 255, (14.0 + 30.0 * frac) as u8),
        );
    }

    // Dark recessed track body
    painter.rect_filled(track, Rounding::same(radius), Color32::from_rgb(16, 20, 18));
    painter.rect_stroke(
        track,
        Rounding::same(radius),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(46, 78, 66, 120)),
    );

    // Smooth silky 3-stop gradient pill (#18e6b8 -> #5a9cfa -> #1ad3ef) with exact semicircular left cap
    let fill_right = (thumb_x + 2.0).min(track.right());
    let total_w = (fill_right - track.left()).max(0.0);
    if total_w > 6.0 && frac > 0.01 {
        let cy = track.center().y;
        // Perfect rounded left endcap circle
        painter.circle_filled(
            Pos2::new(track.left() + radius, cy),
            radius - 0.8,
            slider_gradient_color(0.0),
        );
        let steps = 72usize;
        let seg_w = total_w / steps as f32;
        for i in 0..steps {
            let x0 = track.left() + i as f32 * seg_w;
            let x1 = (x0 + seg_w + 0.9).min(fill_right);
            let xm = 0.5 * (x0 + x1);
            let half_h = if xm < track.left() + radius {
                let d = ((track.left() + radius) - xm).min(radius - 0.8);
                ((radius - 0.8) * (radius - 0.8) - d * d).max(0.0).sqrt()
            } else {
                radius - 0.8
            };
            if half_h > 0.6 {
                let u = ((xm - track.left()) / total_w.max(1.0)).clamp(0.0, 1.0);
                let seg = Rect::from_min_max(Pos2::new(x0, cy - half_h), Pos2::new(x1, cy + half_h));
                painter.rect_filled(seg, Rounding::ZERO, slider_gradient_color(u * frac.max(0.35)));
            }
        }

        // Organically distributed glowing white micro-particles inside filled bar
        let max_particles = (frac * 26.0).round() as u32;
        for idx in 1..=max_particles {
            let h1 = slider_hash(idx * 17 + 3);
            let h2 = slider_hash(idx * 31 + 11);
            let h3 = slider_hash(idx * 53 + 29);
            let h4 = slider_hash(idx * 71 + 41);
            let drift_speed = 0.03 + 0.05 * h3 + frac * 0.03;
            let px_u = ((h1 + time * drift_speed).fract()).clamp(0.05, 0.95);
            let px = track.left() + radius * 0.65 + px_u * (total_w - radius * 1.15).max(4.0);
            let y_base = (h2 * 2.0 - 1.0) * (radius * 0.72);
            let py = cy + y_base + (time * (0.7 + h3 * 1.1) + h4 * TAU).sin() * 1.8;
            let pr = if h4 > 0.66 { 1.75 } else if h4 > 0.3 { 1.25 } else { 0.95 };
            let twinkle = 0.45 + 0.55 * (time * (2.0 + h3 * 2.2) + h4 * 12.0).sin();
            let alpha = (115.0 + 135.0 * twinkle).clamp(80.0, 255.0) as u8;
            painter.circle_filled(
                Pos2::new(px, py),
                pr + 1.0,
                Color32::from_rgba_unmultiplied(210, 246, 255, alpha / 3),
            );
            painter.circle_filled(
                Pos2::new(px, py),
                pr,
                Color32::from_rgba_unmultiplied(246, 252, 255, alpha),
            );
        }
    }

    // Unselected step dots (3 subtle gray dots matching reference)
    for i in 0..=3 {
        let dx = track.left() + radius + (i as f32 / step_count) * (track.width() - track.height());
        if dx > thumb_x + radius * 0.85 {
            painter.circle_filled(
                Pos2::new(dx, track.center().y),
                1.8,
                Color32::from_rgb(108, 114, 120),
            );
        }
    }

    // Glowing white circular knob with cobalt outer rim halo
    let knob_c = Pos2::new(thumb_x, track.center().y);
    painter.circle_filled(
        knob_c,
        radius + 2.8,
        Color32::from_rgba_unmultiplied(92, 152, 255, 78),
    );
    painter.circle_filled(
        knob_c,
        radius + 0.4,
        Color32::from_rgb(90, 148, 248),
    );
    painter.circle_filled(
        knob_c,
        radius - 1.3,
        Color32::from_rgb(240, 246, 255),
    );
}

fn slider_gradient_color(t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |a: f32, b: f32, u: f32| (a + (b - a) * u).clamp(0.0, 255.0) as u8;
    // Stops measured from image_5.png: #18e6b8 -> #5a9cfa -> #1ad3ef
    if t < 0.48 {
        let u = t / 0.48;
        Color32::from_rgb(lerp(24.0, 90.0, u), lerp(230.0, 156.0, u), lerp(184.0, 250.0, u))
    } else {
        let u = (t - 0.48) / 0.52;
        Color32::from_rgb(lerp(90.0, 26.0, u), lerp(156.0, 211.0, u), lerp(250.0, 239.0, u))
    }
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

#[derive(Clone)]
enum PaletteAction {
    NewChat,
    OpenView(crate::ui::MainView),
    ToggleAuxPanel,
    OpenModelMenu,
    SwitchTheme(crate::types::ThemeMode),
    SwitchSession(String),
    SwitchProject(String, String),
    InsertSlash(String),
}

struct PaletteEntry {
    group: &'static str,
    title: String,
    subtitle: String,
    action: PaletteAction,
}

/// Simple fuzzy/prefix score for command palette filtering (higher = better match).
pub fn palette_match_score(query: &str, haystack: &str) -> Option<i32> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Some(0);
    }
    let h = haystack.to_lowercase();
    if h.starts_with(&q) {
        return Some(1000 - h.len() as i32);
    }
    if let Some(pos) = h.find(&q) {
        return Some(600 - pos as i32 * 2 - h.len() as i32);
    }
    // Subsequence match
    let mut chars = h.chars();
    let mut score = 200i32;
    for qc in q.chars() {
        let mut found = false;
        for hc in chars.by_ref() {
            if hc == qc {
                found = true;
                score += 8;
                break;
            }
            score -= 1;
        }
        if !found {
            return None;
        }
    }
    Some(score)
}

pub fn render_command_palette(app: &mut OrbitApp, ctx: &egui::Context) {
    if !app.show_command_palette {
        return;
    }
    let p = app.palette();

    let mut entries = vec![
        PaletteEntry {
            group: "Acción",
            title: "Nueva conversación".to_string(),
            subtitle: "Ctrl+N".to_string(),
            action: PaletteAction::NewChat,
        },
        PaletteEntry {
            group: "Acción",
            title: "Alternar panel auxiliar".to_string(),
            subtitle: "Ctrl+B".to_string(),
            action: PaletteAction::ToggleAuxPanel,
        },
        PaletteEntry {
            group: "Acción",
            title: "Cambiar modelo".to_string(),
            subtitle: app.state.provider.model.clone(),
            action: PaletteAction::OpenModelMenu,
        },
        PaletteEntry {
            group: "Vista",
            title: "Ir a Chat".to_string(),
            subtitle: "Conversación principal".to_string(),
            action: PaletteAction::OpenView(crate::ui::MainView::Chat),
        },
        PaletteEntry {
            group: "Vista",
            title: "Ir a Proyectos".to_string(),
            subtitle: "Workspaces y repositorios".to_string(),
            action: PaletteAction::OpenView(crate::ui::MainView::Projects),
        },
        PaletteEntry {
            group: "Vista",
            title: "Ir a Tareas programadas".to_string(),
            subtitle: "Scheduler cron / one-off".to_string(),
            action: PaletteAction::OpenView(crate::ui::MainView::Scheduler),
        },
        PaletteEntry {
            group: "Vista",
            title: "Ir a Plugins / Customizations".to_string(),
            subtitle: "Skills, Rules, Agents, MCP y Marketplace".to_string(),
            action: PaletteAction::OpenView(crate::ui::MainView::Plugins),
        },
        PaletteEntry {
            group: "Vista",
            title: "Ir a Ajustes".to_string(),
            subtitle: "Ctrl+,".to_string(),
            action: PaletteAction::OpenView(crate::ui::MainView::Settings),
        },
    ];

    for mode in [
        crate::types::ThemeMode::Dark,
        crate::types::ThemeMode::Light,
        crate::types::ThemeMode::System,
        crate::types::ThemeMode::Classic,
    ] {
        entries.push(PaletteEntry {
            group: "Tema",
            title: format!("Tema: {}", mode.label()),
            subtitle: "Cambiar apariencia".to_string(),
            action: PaletteAction::SwitchTheme(mode),
        });
    }

    for sc in crate::slash_commands::slash_catalog() {
        entries.push(PaletteEntry {
            group: "Comando",
            title: sc.trigger.to_string(),
            subtitle: sc.description.to_string(),
            action: PaletteAction::InsertSlash(format!("{} ", sc.trigger)),
        });
    }

    for proj in &app.state.projects {
        entries.push(PaletteEntry {
            group: "Proyecto",
            title: proj.name.clone(),
            subtitle: proj.path.clone(),
            action: PaletteAction::SwitchProject(proj.id.clone(), proj.path.clone()),
        });
    }

    for sess in app.state.sessions.iter().take(12) {
        entries.push(PaletteEntry {
            group: "Chat",
            title: sess.title.clone(),
            subtitle: format!("{} mensajes", sess.messages.len()),
            action: PaletteAction::SwitchSession(sess.id.clone()),
        });
    }

    let query = app.palette_query.clone();
    let mut scored: Vec<(i32, PaletteEntry)> = entries
        .into_iter()
        .filter_map(|e| {
            let text = format!("{} {} {}", e.group, e.title, e.subtitle);
            palette_match_score(&query, &text).map(|sc| (sc, e))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    scored.truncate(14);

    if scored.is_empty() {
        app.palette_selected = 0;
    } else if app.palette_selected >= scored.len() {
        app.palette_selected = scored.len() - 1;
    }

    let move_down = ctx.input(|i| i.key_pressed(egui::Key::ArrowDown));
    let move_up = ctx.input(|i| i.key_pressed(egui::Key::ArrowUp));
    let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
    if move_down && !scored.is_empty() {
        app.palette_selected = (app.palette_selected + 1) % scored.len();
    }
    if move_up && !scored.is_empty() {
        app.palette_selected = if app.palette_selected == 0 {
            scored.len() - 1
        } else {
            app.palette_selected - 1
        };
    }

    let mut chosen: Option<PaletteAction> = None;
    let mut close_now = false;

    egui::Window::new("orbit_command_palette")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(560.0, 410.0))
        .anchor(egui::Align2::CENTER_CENTER, Vec2::new(0.0, -30.0))
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(p.bg_surface)
                .stroke(Stroke::new(1.0_f32, p.border_active))
                .rounding(12.0)
                .inner_margin(14.0),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Ctrl+K").size(11.0).color(p.accent).strong());
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut app.palette_query)
                        .hint_text("Buscar chats, proyectos, comandos, vistas o temas...")
                        .desired_width(430.0),
                );
                resp.request_focus();
                if ui.small_button("Esc").clicked() {
                    close_now = true;
                }
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);

            egui::ScrollArea::vertical()
                .max_height(330.0)
                .show(ui, |ui| {
                    if scored.is_empty() {
                        ui.label(RichText::new("Sin coincidencias.").size(12.0).color(p.text_muted));
                    }
                    for (idx, (_, entry)) in scored.iter().enumerate() {
                        let is_sel = idx == app.palette_selected;
                        let bg = if is_sel {
                            p.bg_elevated
                        } else {
                            Color32::TRANSPARENT
                        };
                        let resp = egui::Frame::none()
                            .fill(bg)
                            .rounding(6.0)
                            .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("[{}]", entry.group))
                                            .size(10.5)
                                            .color(p.text_muted),
                                    );
                                    ui.label(
                                        RichText::new(&entry.title)
                                            .size(12.5)
                                            .color(p.text_primary)
                                            .strong(),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new(&entry.subtitle)
                                                    .size(11.0)
                                                    .color(p.text_muted),
                                            );
                                        },
                                    );
                                });
                            })
                            .response;
                        let click = ui.interact(
                            resp.rect,
                            ui.id().with(("palette_row", idx)),
                            egui::Sense::click(),
                        );
                        if click.clicked() {
                            chosen = Some(entry.action.clone());
                        } else if click.hovered() {
                            app.palette_selected = idx;
                        }
                    }
                });
        });

    if enter && chosen.is_none() {
        if let Some((_, entry)) = scored.get(app.palette_selected) {
            chosen = Some(entry.action.clone());
        }
    }

    if let Some(action) = chosen {
        app.show_command_palette = false;
        app.palette_query.clear();
        app.palette_selected = 0;
        match action {
            PaletteAction::NewChat => app.new_conversation(),
            PaletteAction::OpenView(v) => app.active_view = v,
            PaletteAction::ToggleAuxPanel => app.show_aux_panel = !app.show_aux_panel,
            PaletteAction::OpenModelMenu => app.show_model_menu = true,
            PaletteAction::SwitchTheme(mode) => {
                app.state.theme = mode;
                app.applied_theme = None;
                app.persist();
            }
            PaletteAction::SwitchSession(id) => {
                app.switch_session(&id);
                app.active_view = crate::ui::MainView::Chat;
            }
            PaletteAction::SwitchProject(pid, path) => {
                app.state.active_project_id = Some(pid);
                app.state.workspace = path.clone();
                app.current_dir = std::path::PathBuf::from(path);
                app.refresh_dir();
                app.refresh_customizations();
                app.active_view = crate::ui::MainView::Chat;
                app.persist();
            }
            PaletteAction::InsertSlash(cmd) => {
                app.prompt_input = cmd;
                app.active_view = crate::ui::MainView::Chat;
            }
        }
    } else if close_now {
        app.show_command_palette = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_match_score_ranks_prefix_over_fuzzy() {
        let p = palette_match_score("aj", "Ajustes").expect("prefix");
        let c = palette_match_score("aj", "Ir a Ajustes").expect("contains");
        let f = palette_match_score("aj", "Alternar json").expect("fuzzy");
        assert!(p > c);
        assert!(c > f);
        assert!(palette_match_score("xyz", "Ajustes").is_none());
    }
}

