use chrono::{Duration, Utc};
use eframe::egui::{self, RichText, Rounding, Stroke};
use uuid::Uuid;

use crate::scheduler::CronSchedule;
use crate::types::{ScheduleKind, ScheduledTask, ScheduledTaskState};
use crate::ui::OrbitApp;

pub fn render_scheduler_view(app: &mut OrbitApp, ui: &mut egui::Ui) {
    let p = app.palette();
    ui.heading(RichText::new("Tareas programadas").color(p.text_primary));
    ui.label(
        RichText::new("Automatiza prompts con temporizadores one-off o cron de 5 campos con zona horaria.")
            .size(12.5)
            .color(p.text_muted),
    );
    ui.add_space(8.0);

    egui::Frame::none()
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(10.0))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Nueva tarea").strong());
            ui.horizontal(|ui| {
                ui.label("Nombre:");
                ui.add(egui::TextEdit::singleline(&mut app.new_task_name).desired_width(170.0));
                ui.label("Tipo:");
                ui.selectable_value(&mut app.new_task_kind, ScheduleKind::Cron, "Cron");
                ui.selectable_value(&mut app.new_task_kind, ScheduleKind::OneOff, "One-off");
            });
            ui.horizontal(|ui| {
                if app.new_task_kind == ScheduleKind::Cron {
                    ui.label("Cron (5 campos):");
                    ui.add(
                        egui::TextEdit::singleline(&mut app.new_task_cron)
                            .hint_text("0 9 * * 1-5")
                            .desired_width(160.0),
                    );
                } else {
                    ui.label("Ejecutar en (min):");
                    ui.add(egui::DragValue::new(&mut app.new_task_delay_mins).range(1..=1440));
                }
                ui.label("Zona:");
                ui.add(egui::TextEdit::singleline(&mut app.new_task_tz).desired_width(150.0));
            });
            ui.add(
                egui::TextEdit::multiline(&mut app.new_task_prompt)
                    .hint_text("Prompt a ejecutar cuando se dispare la tarea...")
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
            if ui.button("Crear tarea").clicked() {
                let name = app.new_task_name.trim().to_string();
                let prompt = app.new_task_prompt.trim().to_string();
                if name.is_empty() || prompt.is_empty() {
                    app.status_text = "Completa nombre y prompt".to_string();
                } else if app.new_task_kind == ScheduleKind::Cron
                    && CronSchedule::parse(&app.new_task_cron).is_err()
                {
                    app.status_text = "Expresión cron inválida (se esperan 5 campos)".to_string();
                } else {
                    let fire_at = if app.new_task_kind == ScheduleKind::OneOff {
                        Some(Utc::now() + Duration::minutes(app.new_task_delay_mins as i64))
                    } else {
                        None
                    };
                    let task = ScheduledTask {
                        id: Uuid::new_v4().to_string(),
                        name,
                        prompt,
                        project_id: app.state.active_project_id.clone(),
                        kind: app.new_task_kind,
                        cron_expr: app.new_task_cron.trim().to_string(),
                        fire_at,
                        timezone: app.new_task_tz.trim().to_string(),
                        state: ScheduledTaskState::Active,
                        last_run: None,
                        last_result: String::new(),
                        run_count: 0,
                        logs: Vec::new(),
                        created_at: Utc::now(),
                    };
                    app.state.scheduled_tasks.insert(0, task);
                    app.new_task_name.clear();
                    app.new_task_prompt.clear();
                    app.persist();
                    app.status_text = "Tarea programada creada".to_string();
                }
            }
        });

    ui.add_space(10.0);
    let mut toggle_id = None;
    let mut delete_id = None;
    let mut run_now_id = None;

    egui::ScrollArea::vertical().id_salt("scheduler_list_scroll").show(ui, |ui| {
        if app.state.scheduled_tasks.is_empty() {
            ui.label(RichText::new("No hay tareas programadas todavía.").color(p.text_muted));
        }
        for t in &app.state.scheduled_tasks {
            let state_col = match t.state {
                ScheduledTaskState::Active => p.green,
                ScheduledTaskState::Paused => p.amber,
                ScheduledTaskState::Completed => p.accent,
                ScheduledTaskState::Error => p.red,
            };
            egui::Frame::none()
                .fill(p.bg_surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .rounding(Rounding::same(10.0))
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&t.name).strong().size(13.5));
                        ui.label(RichText::new(t.state.label()).size(11.0).color(state_col));
                        let sched = if t.kind == ScheduleKind::Cron {
                            format!("{} ({})", t.cron_expr, t.timezone)
                        } else {
                            t.fire_at
                                .map(|d| d.format("once %Y-%m-%d %H:%M UTC").to_string())
                                .unwrap_or_else(|| "once".to_string())
                        };
                        ui.label(RichText::new(sched).monospace().size(11.0).color(p.text_muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Eliminar").clicked() {
                                delete_id = Some(t.id.clone());
                            }
                            let pause_lbl = if t.state == ScheduledTaskState::Active {
                                "Pausar"
                            } else {
                                "Reanudar"
                            };
                            if ui.small_button(pause_lbl).clicked() {
                                toggle_id = Some(t.id.clone());
                            }
                            if ui.small_button("Ejecutar ahora").clicked() {
                                run_now_id = Some(t.id.clone());
                            }
                        });
                    });
                    ui.label(RichText::new(&t.prompt).size(12.0).color(p.text_primary));
                    if !t.last_result.is_empty() {
                        ui.label(
                            RichText::new(format!("Último resultado ({}x): {}", t.run_count, t.last_result))
                                .size(11.0)
                                .color(p.text_muted),
                        );
                    }
                });
            ui.add_space(6.0);
        }
    });

    if let Some(id) = toggle_id {
        if let Some(t) = app.state.scheduled_tasks.iter_mut().find(|t| t.id == id) {
            t.state = if t.state == ScheduledTaskState::Active {
                ScheduledTaskState::Paused
            } else {
                ScheduledTaskState::Active
            };
        }
        app.persist();
    }
    if let Some(id) = delete_id {
        app.state.scheduled_tasks.retain(|t| t.id != id);
        app.persist();
    }
    if let Some(id) = run_now_id {
        app.fire_scheduled_task(&id);
    }
}
