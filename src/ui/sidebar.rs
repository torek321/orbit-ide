use eframe::egui::{self, Color32, RichText, Rounding, Sense, Stroke, Vec2};

use crate::icons::{
    draw_clock_icon, draw_folder_icon, draw_gear_icon, draw_grid_icon, draw_plus_icon,
    draw_search_icon, paint_icon_box,
};
use crate::ui::OrbitApp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainView {
    Chat,
    Projects,
    Scheduler,
    Plugins,
    Settings,
}

pub fn render_sidebar(app: &mut OrbitApp, ctx: &egui::Context) {
    let p = app.palette();

    egui::SidePanel::left("orbit_sidebar")
        .resizable(true)
        .default_width(248.0)
        .min_width(196.0)
        .max_width(340.0)
        .frame(
            egui::Frame::none()
                .fill(p.bg_sidebar)
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(egui::Margin::symmetric(10.0, 10.0)),
        )
        .show(ctx, |ui| {
            // Primary Antigravity navigation
            if nav_button(ui, app.active_view == MainView::Chat, "Nueva conversación", None, &p, |painter, rect, col| {
                draw_plus_icon(painter, rect, col);
            }) {
                app.new_conversation();
            }
            ui.add_space(2.0);
            if nav_button(
                ui,
                app.active_view == MainView::Projects,
                "Proyectos",
                Some(app.state.projects.len()),
                &p,
                draw_folder_icon,
            ) {
                app.active_view = MainView::Projects;
            }
            if nav_button(
                ui,
                app.active_view == MainView::Scheduler,
                "Tareas programadas",
                Some(app.state.scheduled_tasks.len()),
                &p,
                draw_clock_icon,
            ) {
                app.active_view = MainView::Scheduler;
            }
            if nav_button(
                ui,
                app.active_view == MainView::Plugins,
                "Plugins / Customizations",
                Some(app.skills.len() + app.plugins.len()),
                &p,
                draw_grid_icon,
            ) {
                app.active_view = MainView::Plugins;
            }
            if nav_button(
                ui,
                app.active_view == MainView::Settings,
                "Ajustes",
                None,
                &p,
                draw_gear_icon,
            ) {
                app.active_view = MainView::Settings;
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            // Active project badge
            if let Some(proj) = app.state.active_project() {
                ui.horizontal(|ui| {
                    let r = paint_icon_box(ui, 12.0);
                    draw_folder_icon(ui.painter(), r, p.accent);
                    ui.label(
                        RichText::new(&proj.name)
                            .size(11.5)
                            .strong()
                            .color(p.text_primary),
                    );
                });
                ui.add_space(4.0);
            }

            // Search box for conversations
            egui::Frame::none()
                .fill(p.bg_surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(6.0, 4.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let r = paint_icon_box(ui, 12.0);
                        draw_search_icon(ui.painter(), r, p.text_muted);
                        ui.add(
                            egui::TextEdit::singleline(&mut app.history_search)
                                .frame(false)
                                .hint_text("Buscar chats...")
                                .desired_width(ui.available_width()),
                        );
                    });
                });
            ui.add_space(6.0);

            // Conversation list
            let active_id = app.state.active_session_id.clone();
            let q = app.history_search.to_lowercase();
            let mut switch_id = None;
            let mut delete_id = None;
            let mut start_rename: Option<(String, String)> = None;
            let mut commit_rename = false;

            egui::ScrollArea::vertical()
                .id_salt("sidebar_sessions_scroll")
                .show(ui, |ui| {
                    for s in &app.state.sessions {
                        if !q.is_empty() && !s.title.to_lowercase().contains(&q) {
                            continue;
                        }
                        let is_selected = s.id == active_id;

                        if app.renaming_session_id.as_deref() == Some(s.id.as_str()) {
                            ui.horizontal(|ui| {
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut app.rename_buffer)
                                        .desired_width(ui.available_width() - 48.0),
                                );
                                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                {
                                    commit_rename = true;
                                }
                                if ui.small_button("OK").clicked() {
                                    commit_rename = true;
                                }
                            });
                            continue;
                        }

                        let row = egui::Frame::none()
                            .fill(if is_selected {
                                p.bg_elevated
                            } else {
                                Color32::TRANSPARENT
                            })
                            .rounding(Rounding::same(6.0))
                            .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let title = if s.title.chars().count() > 22 {
                                        format!("{}…", s.title.chars().take(22).collect::<String>())
                                    } else {
                                        s.title.clone()
                                    };
                                    let resp = ui.add(
                                        egui::Label::new(RichText::new(title).size(12.2).color(
                                            if is_selected {
                                                p.text_primary
                                            } else {
                                                p.text_muted
                                            },
                                        ))
                                        .sense(Sense::click()),
                                    );
                                    if resp.clicked() {
                                        switch_id = Some(s.id.clone());
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if app.state.sessions.len() > 1
                                                && ui
                                                    .small_button("×")
                                                    .on_hover_text("Eliminar")
                                                    .clicked()
                                            {
                                                delete_id = Some(s.id.clone());
                                            }
                                            if ui
                                                .small_button("e")
                                                .on_hover_text("Renombrar")
                                                .clicked()
                                            {
                                                start_rename =
                                                    Some((s.id.clone(), s.title.clone()));
                                            }
                                        },
                                    );
                                });
                            });
                        if row.response.clicked() {
                            switch_id = Some(s.id.clone());
                        }
                    }
                });

            if commit_rename {
                if let Some(rid) = app.renaming_session_id.take() {
                    let new_title = app.rename_buffer.trim().to_string();
                    if !new_title.is_empty() {
                        if let Some(s) = app.state.sessions.iter_mut().find(|s| s.id == rid) {
                            s.title = new_title;
                        }
                        app.persist();
                    }
                }
            }
            if let Some((rid, title)) = start_rename {
                app.renaming_session_id = Some(rid);
                app.rename_buffer = title;
            }
            if let Some(id) = switch_id {
                app.switch_session(&id);
                app.active_view = MainView::Chat;
            }
            if let Some(id) = delete_id {
                app.delete_session(&id);
            }
        });
}

fn nav_button(
    ui: &mut egui::Ui,
    active: bool,
    label: &str,
    badge: Option<usize>,
    p: &crate::ui::theme::Palette,
    icon_fn: impl FnOnce(&egui::Painter, egui::Rect, Color32),
) -> bool {
    let fill = if active {
        p.bg_elevated
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active { p.text_primary } else { p.text_muted };

    let resp = egui::Frame::none()
        .fill(fill)
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let r = paint_icon_box(ui, 14.0);
                icon_fn(ui.painter(), r, if active { p.accent } else { fg });
                ui.label(RichText::new(label).size(12.4).color(fg));
                if let Some(count) = badge {
                    if count > 0 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(count.to_string())
                                    .size(10.5)
                                    .color(p.text_muted),
                            );
                        });
                    }
                }
            });
        })
        .response;

    let click = ui.interact(
        resp.rect,
        ui.id().with(("nav", label)),
        Sense::click(),
    );
    if click.hovered() && !active {
        ui.painter()
            .rect_stroke(resp.rect, Rounding::same(6.0), Stroke::new(1.0_f32, p.border));
    }
    if active {
        let bar = egui::Rect::from_min_max(
            resp.rect.left_top() + Vec2::new(0.0, 4.0),
            egui::pos2(resp.rect.left() + 2.5, resp.rect.bottom() - 4.0),
        );
        ui.painter().rect_filled(bar, 2.0, p.accent);
    }
    click.clicked()
}
