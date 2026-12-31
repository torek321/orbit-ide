use base64::Engine;
use eframe::egui::{self, Color32, Pos2, RichText, Rounding, Sense, Stroke, Vec2};
use image::{ImageBuffer, Rgba};
use uuid::Uuid;

use crate::icons::{
    draw_black_hole_icon, draw_bolt_icon, draw_chevron_down, draw_claude_starburst,
    draw_context_ring, draw_model_ring, draw_shield_icon, paint_icon_box,
};
use crate::mentions::{apply_mention, build_mention_suggestions, extract_active_mention};
use crate::slash_commands::filter_slash_commands;
use crate::types::{
    ApprovalDecision, Attachment, PermissionMode, ProviderKind, Role, SendShortcut, StepStatus,
};
use crate::ui::markdown::render_markdown;
use crate::ui::OrbitApp;

pub fn render_chat_view(app: &mut OrbitApp, ctx: &egui::Context) {
    handle_dropped_files(app, ctx);
    render_composer_panel(app, ctx);
    render_messages_panel(app, ctx);
}

fn handle_dropped_files(app: &mut OrbitApp, ctx: &egui::Context) {
    let dropped = ctx.input(|i| i.raw.dropped_files.clone());
    for df in dropped {
        if let Some(path) = df.path {
            if let Ok(bytes) = std::fs::read(&path) {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "archivo".to_string());
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                let (mime_type, is_image) = match ext.as_str() {
                    "png" => ("image/png".to_string(), true),
                    "jpg" | "jpeg" => ("image/jpeg".to_string(), true),
                    "webp" => ("image/webp".to_string(), true),
                    "gif" => ("image/gif".to_string(), true),
                    _ => ("text/plain".to_string(), false),
                };
                let data_base64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
                app.pending_attachments.push(Attachment {
                    id: Uuid::new_v4().to_string(),
                    name,
                    mime_type,
                    path: Some(path.display().to_string()),
                    size_bytes: bytes.len(),
                    data_base64,
                    is_image,
                });
                app.status_text = "Archivo adjuntado".to_string();
            }
        }
    }
}

fn paste_clipboard_image(app: &mut OrbitApp) {
    let Ok(mut cb) = arboard::Clipboard::new() else {
        app.status_text = "No se pudo acceder al portapapeles".to_string();
        return;
    };
    let Ok(img) = cb.get_image() else {
        app.status_text = "No hay imagen en el portapapeles".to_string();
        return;
    };
    let raw_bytes = img.bytes.into_owned();
    let Some(buf) = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(
        img.width as u32,
        img.height as u32,
        raw_bytes,
    ) else {
        return;
    };
    let mut png_bytes = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png_bytes);
    if image::ImageEncoder::write_image(
        encoder,
        buf.as_raw(),
        buf.width(),
        buf.height(),
        image::ExtendedColorType::Rgba8,
    )
    .is_ok()
    {
        let data_base64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);
        app.pending_attachments.push(Attachment {
            id: Uuid::new_v4().to_string(),
            name: format!("captura_{}x{}.png", img.width, img.height),
            mime_type: "image/png".to_string(),
            path: None,
            size_bytes: png_bytes.len(),
            data_base64,
            is_image: true,
        });
        app.status_text = "Imagen pegada desde portapapeles".to_string();
    }
}

fn render_composer_panel(app: &mut OrbitApp, ctx: &egui::Context) {
    let p = app.palette();
    let max_w = app.state.conversation_width;

    egui::TopBottomPanel::bottom("orbit_composer_panel")
        .resizable(false)
        .show_separator_line(false)
        .frame(
            egui::Frame::none()
                .fill(p.bg_canvas)
                .inner_margin(egui::Margin::symmetric(16.0, 10.0)),
        )
        .show(ctx, |ui| {
            let col_width = ui.available_width().min(max_w);
            let side_pad = ((ui.available_width() - col_width) * 0.5).max(0.0);

            ui.horizontal(|ui| {
                if side_pad > 0.0 {
                    ui.add_space(side_pad);
                }
                ui.vertical(|ui| {
                    ui.set_width(col_width);

                    // 1. Slash command autocomplete popover
                    let slash_matches = filter_slash_commands(&app.prompt_input);
                    if !slash_matches.is_empty() {
                        let mut picked = None;
                        egui::Frame::none()
                            .fill(p.bg_surface)
                            .stroke(Stroke::new(1.0_f32, p.border_active))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(8.0)
                            .show(ui, |ui| {
                                ui.set_width(col_width - 16.0);
                                ui.label(
                                    RichText::new("Comandos /")
                                        .size(10.5)
                                        .strong()
                                        .color(p.text_muted),
                                );
                                for cmd in slash_matches.iter().take(7) {
                                    if ui
                                        .selectable_label(
                                            false,
                                            format!("{}  —  {} ({})", cmd.label, cmd.description, cmd.category),
                                        )
                                        .clicked()
                                    {
                                        picked = Some(cmd.trigger);
                                    }
                                }
                            });
                        if let Some(trig) = picked {
                            if trig == "/schedule" {
                                app.active_view = crate::ui::sidebar::MainView::Scheduler;
                                app.prompt_input.clear();
                            } else {
                                app.prompt_input = format!("{trig} ");
                            }
                        }
                        ui.add_space(4.0);
                    } else if let Some(q) = extract_active_mention(&app.prompt_input) {
                        // 2. @ Mention autocomplete popover
                        let suggestions = build_mention_suggestions(
                            q,
                            &app.state.workspace,
                            &app.state.sessions,
                            &app.rules,
                            &app.mcp_statuses,
                            !app.terminal.history.is_empty(),
                        );
                        if !suggestions.is_empty() {
                            let mut chosen = None;
                            egui::Frame::none()
                                .fill(p.bg_surface)
                                .stroke(Stroke::new(1.0_f32, p.border_active))
                                .rounding(Rounding::same(10.0))
                                .inner_margin(8.0)
                                .show(ui, |ui| {
                                    ui.set_width(col_width - 16.0);
                                    ui.label(
                                        RichText::new("Menciones @")
                                            .size(10.5)
                                            .strong()
                                            .color(p.text_muted),
                                    );
                                    egui::ScrollArea::vertical()
                                        .id_salt("mention_popup_scroll")
                                        .max_height(180.0)
                                        .show(ui, |ui| {
                                            for item in &suggestions {
                                                let txt = format!(
                                                    "[{}] {}  —  {}",
                                                    item.kind.badge(),
                                                    item.label,
                                                    item.detail
                                                );
                                                if ui.selectable_label(false, txt).clicked() {
                                                    chosen = Some(item.insert_text.clone());
                                                }
                                            }
                                        });
                                });
                            if let Some(insert) = chosen {
                                app.prompt_input = apply_mention(&app.prompt_input, &insert);
                            }
                            ui.add_space(4.0);
                        }
                    }

                    // 3. Inline approval request banner
                    let mut decision = None;
                    if let Some(req) = &app.pending_approval {
                        egui::Frame::none()
                            .fill(p.bg_elevated)
                            .stroke(Stroke::new(1.2_f32, p.amber))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                            .show(ui, |ui| {
                                ui.set_width(col_width - 24.0);
                                ui.horizontal(|ui| {
                                    let r = paint_icon_box(ui, 15.0);
                                    draw_shield_icon(ui.painter(), r, p.amber, false);
                                    ui.label(
                                        RichText::new(format!("Permiso: {}", req.tool_name))
                                            .strong()
                                            .size(12.5)
                                            .color(p.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(&req.reason).size(11.5).color(p.text_muted),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .button(RichText::new("Rechazar").color(p.red))
                                                .clicked()
                                            {
                                                decision = Some(ApprovalDecision::Deny);
                                            }
                                            if ui
                                                .button(
                                                    RichText::new("Siempre en proyecto")
                                                        .color(p.accent),
                                                )
                                                .clicked()
                                            {
                                                decision =
                                                    Some(ApprovalDecision::AllowAlwaysInProject);
                                            }
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new("Permitir")
                                                            .strong()
                                                            .color(p.green),
                                                    )
                                                    .fill(p.green_bg)
                                                    .stroke(Stroke::new(1.0_f32, p.green_border))
                                                    .rounding(Rounding::same(6.0)),
                                                )
                                                .clicked()
                                            {
                                                decision = Some(ApprovalDecision::AllowOnce);
                                            }
                                        },
                                    );
                                });
                                let prev = if req.arguments.len() > 160 {
                                    format!("{}…", &req.arguments[..160])
                                } else {
                                    req.arguments.clone()
                                };
                                ui.label(RichText::new(prev).monospace().size(11.0).color(p.text_muted));
                            });
                        ui.add_space(6.0);
                    }
                    if let Some(d) = decision {
                        app.resolve_approval(d);
                    }

                    // 4. Attachments strip (if any)
                    if !app.pending_attachments.is_empty() {
                        let mut remove_idx = None;
                        ui.horizontal_wrapped(|ui| {
                            for (i, att) in app.pending_attachments.iter().enumerate() {
                                egui::Frame::none()
                                    .fill(p.bg_elevated)
                                    .stroke(Stroke::new(1.0_f32, p.border))
                                    .rounding(Rounding::same(6.0))
                                    .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let tag = if att.is_image { "IMG" } else { "FILE" };
                                            ui.label(
                                                RichText::new(format!("[{tag}] {}", att.name))
                                                    .size(11.0)
                                                    .color(p.text_primary),
                                            );
                                            if ui.small_button("×").clicked() {
                                                remove_idx = Some(i);
                                            }
                                        });
                                    });
                            }
                        });
                        if let Some(i) = remove_idx {
                            app.pending_attachments.remove(i);
                        }
                        ui.add_space(4.0);
                    }

                    // 5. Composer card
                    egui::Frame::none()
                        .fill(p.bg_surface)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .rounding(Rounding::same(12.0))
                        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let input_id = egui::Id::new("orbit_composer_input");
                                let has_focus_before = ui.ctx().memory(|m| m.has_focus(input_id));
                                let send_mode = app.state.shortcuts.send_message;
                                let mut shortcut_send = false;
                                if has_focus_before && !app.is_busy {
                                    match send_mode {
                                        SendShortcut::Enter => {
                                            if ui.input_mut(|i| {
                                                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                                            }) {
                                                shortcut_send = true;
                                            }
                                        }
                                        SendShortcut::CtrlEnter => {
                                            if ui.input_mut(|i| {
                                                i.consume_key(egui::Modifiers::CTRL, egui::Key::Enter)
                                            }) {
                                                shortcut_send = true;
                                            }
                                        }
                                    }
                                }

                                let hint = match send_mode {
                                    SendShortcut::Enter => {
                                        "Escribe tu mensaje (Intro envía · Shift+Intro salto de línea · / comandos · @ menciones)..."
                                    }
                                    SendShortcut::CtrlEnter => {
                                        "Escribe tu mensaje (Ctrl+Intro envía · / comandos · @ menciones)..."
                                    }
                                };
                                let text_edit = egui::TextEdit::multiline(&mut app.prompt_input)
                                    .id(input_id)
                                    .hint_text(hint)
                                    .frame(false)
                                    .desired_rows(2)
                                    .desired_width((ui.available_width() - 140.0).max(160.0));
                                ui.add(text_edit);

                                if ui
                                    .small_button("Img")
                                    .on_hover_text("Pegar imagen del portapapeles")
                                    .clicked()
                                {
                                    paste_clipboard_image(app);
                                }

                                let send_btn = ui.add_enabled(
                                    !app.is_busy,
                                    egui::Button::new(RichText::new("Enviar").strong().size(12.5))
                                        .rounding(Rounding::same(8.0))
                                        .min_size(Vec2::new(72.0, 38.0)),
                                );
                                if send_btn.clicked() || shortcut_send {
                                    app.send_prompt();
                                }
                            });
                        });

                    ui.add_space(6.0);

                    // 6. Bottom bar BELOW composer: Model pill | tok/s · Caché · Context ring · Permissions pill
                    ui.horizontal(|ui| {
                        render_bottom_model_pill(app, ui);
                        if let Some(status) = &app.model_fetch_status {
                            ui.label(RichText::new(status).size(11.0).color(p.text_muted));
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            render_bottom_permissions_pill(app, ui);
                            if app.state.show_telemetry_bar {
                                ui.label(RichText::new("·").color(p.text_muted));

                                let metrics = app.active_session().metrics.clone();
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

                                ui.label(
                                    RichText::new(format!("{:.1}%", metrics.cache_hit_pct))
                                        .size(11.5)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.label(RichText::new("Caché").size(11.5).color(p.text_muted));

                                ui.label(RichText::new("·").color(p.text_muted));

                                ui.label(RichText::new("tok/s").size(11.5).color(p.text_muted));
                                ui.label(
                                    RichText::new(format!("{:.1}", metrics.tokens_per_sec))
                                        .size(11.5)
                                        .strong()
                                        .color(p.text_primary),
                                );
                            }
                        });
                    });
                });
            });
        });
}

fn render_messages_panel(app: &mut OrbitApp, ctx: &egui::Context) {
    let p = app.palette();
    let max_w = app.state.conversation_width;
    let should_scroll = app.scroll_to_bottom;
    let steps = app.active_session().steps.clone();
    let messages = app.active_session().messages.clone();

    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(p.bg_canvas)
                .inner_margin(egui::Margin::symmetric(0.0, 10.0)),
        )
        .show(ctx, |ui| {
            let avail_w = ui.available_width();
            let col_width = (avail_w - 40.0).clamp(320.0, max_w);
            let side_pad = ((avail_w - col_width) * 0.5).max(16.0);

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
                                        StepStatus::Skipped => ("[-]", p.text_muted),
                                        StepStatus::Pending => ("[ ]", p.text_muted),
                                    };
                                    ui.label(
                                        RichText::new(format!("{icon} {}", st.title))
                                            .size(11.8)
                                            .color(col),
                                    );
                                }
                            });
                        });
                });
                ui.add_space(8.0);
            }

            egui::ScrollArea::vertical()
                .id_salt("orbit_chat_scroll_v3")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(6.0);
                    if messages.is_empty() && !app.is_busy {
                        let t = ctx.input(|i| i.time as f32);
                        ui.add_space((ui.available_height() * 0.22).max(28.0));
                        ui.vertical_centered(|ui| {
                            let hero_rect = paint_icon_box(ui, 92.0);
                            draw_black_hole_icon(ui.painter(), hero_rect, t);
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new("Orbit")
                                    .size(22.0)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.label(
                                RichText::new("¿En qué trabajamos hoy?")
                                    .size(13.0)
                                    .color(p.text_muted),
                            );
                        });
                    }
                    for (idx, msg) in messages.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add_space(side_pad);
                            ui.vertical(|ui| {
                                ui.set_width(col_width);
                                match msg.role {
                                    Role::User => {
                                        let max_text_w = (col_width * 0.72 - 24.0).max(120.0);
                                        let text_font = egui::FontId::proportional(13.5);
                                        let galley = ui.painter().layout(
                                            msg.content.clone(),
                                            text_font,
                                            p.text_primary,
                                            max_text_w,
                                        );
                                        let mut content_w = galley.size().x;
                                        if !msg.attachments.is_empty() {
                                            let att_summary: String = msg
                                                .attachments
                                                .iter()
                                                .map(|a| format!("[{}] ", a.name))
                                                .collect();
                                            let att_galley = ui.painter().layout(
                                                att_summary,
                                                egui::FontId::proportional(10.5),
                                                p.accent,
                                                max_text_w,
                                            );
                                            content_w = content_w.max(att_galley.size().x);
                                        }
                                        let bubble_outer_w = (content_w + 26.0).min(col_width * 0.78).max(52.0);
                                        let left_pad = (col_width - bubble_outer_w).max(0.0);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 0.0;
                                            if left_pad > 0.0 {
                                                ui.add_space(left_pad);
                                            }
                                            egui::Frame::none()
                                                .fill(p.bg_user_msg)
                                                .stroke(Stroke::new(1.0_f32, p.border))
                                                .rounding(Rounding::same(12.0))
                                                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                                                .show(ui, |ui| {
                                                    ui.set_max_width(max_text_w);
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&msg.content)
                                                                .size(13.5)
                                                                .color(p.text_primary),
                                                        )
                                                        .wrap(),
                                                    );
                                                    if !msg.attachments.is_empty() {
                                                        ui.horizontal_wrapped(|ui| {
                                                            for a in &msg.attachments {
                                                                ui.label(
                                                                    RichText::new(format!(
                                                                        "[{}]",
                                                                        a.name
                                                                    ))
                                                                    .size(10.5)
                                                                    .color(p.accent),
                                                                );
                                                            }
                                                        });
                                                    }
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
                                                let tname =
                                                    msg.tool_name.as_deref().unwrap_or("Herramienta");
                                                ui.collapsing(
                                                    RichText::new(tname)
                                                        .size(11.5)
                                                        .strong()
                                                        .color(p.green),
                                                    |ui| {
                                                        render_markdown(
                                                            ui,
                                                            &msg.content,
                                                            &p,
                                                            &format!("tool_{idx}"),
                                                        );
                                                    },
                                                );
                                            });
                                    }
                                    Role::Assistant | Role::System => {
                                        ui.horizontal(|ui| {
                                            let r = paint_icon_box(ui, 16.0);
                                            let t = ctx.input(|i| i.time as f32);
                                            draw_black_hole_icon(ui.painter(), r, t);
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
                                        render_markdown(
                                            ui,
                                            &msg.content,
                                            &p,
                                            &format!("msg_{idx}"),
                                        );
                                    }
                                }
                            });
                        });
                        ui.add_space(12.0);
                    }

                    // Animated loading dots while thinking or executing tools
                    if app.is_busy {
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
                                            for i in 0..3 {
                                                let phase =
                                                    (time * 5.2 - i as f64 * 0.55).sin();
                                                let lift = (phase as f32).max(0.0) * 4.5;
                                                let alpha = (110.0 + (phase as f32 + 1.0) * 72.0)
                                                    .clamp(90.0, 255.0)
                                                    as u8;
                                                let cx = dots_rect.left() + 8.0 + i as f32 * 12.0;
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
                                            let status_line = if let Some(st) = app.busy_started_at {
                                                format!("{} · {:.1}s", app.status_text, st.elapsed().as_secs_f32())
                                            } else {
                                                app.status_text.clone()
                                            };
                                            ui.label(
                                                RichText::new(status_line)
                                                    .size(12.5)
                                                    .color(p.text_muted),
                                            );
                                        });
                                    });
                            });
                        });
                        ui.add_space(10.0);
                    }

                    let anchor = ui.allocate_space(Vec2::new(1.0, 4.0)).1;
                    if should_scroll {
                        ui.scroll_to_rect(anchor, Some(egui::Align::BOTTOM));
                    }
                });
        });

    if should_scroll {
        app.scroll_to_bottom = false;
    }
}

fn render_bottom_model_pill(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let provider = app.state.provider.kind;
    let model_name = app.current_model_display_name();
    let lvl = app.state.provider.thinking_level.label();

    let resp = egui::Frame::none()
        .fill(if app.show_model_menu {
            p.green_bg
        } else {
            p.bg_surface
        })
        .stroke(Stroke::new(
            1.0_f32,
            if app.show_model_menu {
                p.green_border
            } else {
                p.border
            },
        ))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let r = paint_icon_box(ui, 16.0);
                match provider {
                    ProviderKind::Gemini => {
                        let t = ui.ctx().input(|i| i.time as f32);
                        let spec = crate::ui::periodic_selector::gemini_element_specs()
                            .iter()
                            .find(|s| s.model_id == app.state.provider.model)
                            .unwrap_or(&crate::ui::periodic_selector::gemini_element_specs()[1]);
                        crate::ui::periodic_selector::draw_element_literal_icon(
                            ui.painter(),
                            r,
                            spec.model_id,
                            spec.color,
                            app.state.provider.thinking_level,
                            t,
                        );
                    }
                    ProviderKind::Anthropic => {
                        draw_claude_starburst(ui.painter(), r, Color32::from_rgb(232, 138, 102))
                    }
                    _ => draw_model_ring(ui.painter(), r, Color32::from_rgb(168, 185, 220)),
                }
                ui.label(RichText::new(model_name).size(12.0).color(p.text_primary));
                ui.label(RichText::new(lvl).size(11.5).strong().color(p.green));
                let chev = paint_icon_box(ui, 10.0);
                draw_chevron_down(ui.painter(), chev, p.text_muted);
            });
        })
        .response;

    let click = ui.interact(resp.rect, ui.id().with("bottom_model_pill"), Sense::click());
    if click.clicked() {
        app.show_model_menu = !app.show_model_menu;
        if app.show_model_menu {
            app.show_permissions_menu = false;
        }
    }
}

fn render_bottom_permissions_pill(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    let mode = app.state.effective_tool_policy();

    let resp = egui::Frame::none()
        .fill(if app.show_permissions_menu {
            p.bg_elevated
        } else {
            Color32::TRANSPARENT
        })
        .stroke(if app.show_permissions_menu {
            Stroke::new(1.0_f32, p.border_active)
        } else {
            Stroke::NONE
        })
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(6.0, 3.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let chev = paint_icon_box(ui, 10.0);
                draw_chevron_down(ui.painter(), chev, p.text_muted);
                ui.label(RichText::new(mode.short_label()).size(11.5).color(p.text_primary));
                let icon_rect = paint_icon_box(ui, 13.0);
                match mode {
                    PermissionMode::Turbo => draw_bolt_icon(ui.painter(), icon_rect, p.red),
                    PermissionMode::ProceedInSandbox => {
                        draw_shield_icon(ui.painter(), icon_rect, p.accent, false)
                    }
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
    if click.clicked() {
        app.show_permissions_menu = !app.show_permissions_menu;
        if app.show_permissions_menu {
            app.show_model_menu = false;
        }
    }
}
