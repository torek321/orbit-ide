use std::f32::consts::{PI, TAU};

use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};

use crate::types::{ThinkingLevel};
use crate::ui::OrbitApp;

#[derive(Clone, Copy)]
pub struct GeminiElementSpec {
    pub model_id: &'static str,
    pub symbol: &'static str,
    pub atomic_num: u8,
    pub title: &'static str,
    pub badge: &'static str,
    pub tags: [&'static str; 3],
    pub color: Color32,
    pub color_dim: Color32,
    /// Relative spec values [Reasoning, Speed, Coding, Multimodal, Context] in 0.0..=1.0
    pub radar: [f32; 5],
    pub row: usize,
    pub col: usize,
    pub is_aux: bool,
    pub default_thinking: ThinkingLevel,
    pub speed_hint: &'static str,
}

pub fn gemini_element_specs() -> &'static [GeminiElementSpec] {
    const SPECS: &[GeminiElementSpec] = &[
        GeminiElementSpec {
            model_id: "gemini-4-hydrogen",
            symbol: "H",
            atomic_num: 1,
            title: "Gemini Hydrogen",
            badge: "1 H · CYAN · BALANCED",
            tags: ["Ligero", "1M Ctx", "General"],
            color: Color32::from_rgb(96, 204, 255),
            color_dim: Color32::from_rgb(20, 56, 78),
            radar: [0.76, 0.88, 0.80, 0.84, 1.00],
            row: 0,
            col: 0,
            is_aux: false,
            default_thinking: ThinkingLevel::High,
            speed_hint: "Rápido",
        },
        GeminiElementSpec {
            model_id: "gemini-helium",
            symbol: "He",
            atomic_num: 2,
            title: "Gemini Helium",
            badge: "2 HE · EMERALD · FAST",
            tags: ["Ejecución ágil", "1M Rápido", "Iteración"],
            color: Color32::from_rgb(56, 224, 162),
            color_dim: Color32::from_rgb(16, 62, 48),
            radar: [0.80, 0.96, 0.86, 0.88, 1.00],
            row: 0,
            col: 17,
            is_aux: false,
            default_thinking: ThinkingLevel::Low,
            speed_hint: "Ultra-rápido",
        },
        GeminiElementSpec {
            model_id: "gemini-4-carbon",
            symbol: "C",
            atomic_num: 6,
            title: "Gemini Carbon",
            badge: "6 C · SAPPHIRE · FRONTIER",
            tags: ["Razonamiento máx.", "1M Ctx", "Código complejo"],
            color: Color32::from_rgb(64, 148, 255),
            color_dim: Color32::from_rgb(18, 44, 86),
            radar: [0.99, 0.62, 0.97, 0.96, 1.00],
            row: 1,
            col: 13,
            is_aux: false,
            default_thinking: ThinkingLevel::Medium,
            speed_hint: "Profundo",
        },
        GeminiElementSpec {
            model_id: "gemini-4-neon",
            symbol: "Ne",
            atomic_num: 10,
            title: "Gemini Neon",
            badge: "10 NE · PLASMA · PRO",
            tags: ["Alta inteligencia", "1M Ctx", "Fin a fin"],
            color: Color32::from_rgb(255, 106, 62),
            color_dim: Color32::from_rgb(82, 30, 18),
            radar: [0.94, 0.82, 0.95, 0.94, 1.00],
            row: 1,
            col: 17,
            is_aux: false,
            default_thinking: ThinkingLevel::High,
            speed_hint: "Ágil + Pro",
        },
        // AUX keypad models
        GeminiElementSpec {
            model_id: "orchestrator-neon",
            symbol: "Orch-N",
            atomic_num: 0,
            title: "Orchestrator (Neon)",
            badge: "AUX · PLANNER + EXEC",
            tags: ["Neon → Helium", "Auto-delegado", "1M Ctx"],
            color: Color32::from_rgb(232, 128, 86),
            color_dim: Color32::from_rgb(68, 36, 48),
            radar: [0.95, 0.86, 0.96, 0.92, 1.00],
            row: 0,
            col: 0,
            is_aux: true,
            default_thinking: ThinkingLevel::High,
            speed_hint: "Híbrido",
        },
        GeminiElementSpec {
            model_id: "orchestrator-carbon",
            symbol: "Orch-C",
            atomic_num: 0,
            title: "Orchestrator (Carbon)",
            badge: "AUX · PLANNER + EXEC",
            tags: ["Carbon → Helium", "Arquitectura", "1M Ctx"],
            color: Color32::from_rgb(138, 132, 255),
            color_dim: Color32::from_rgb(38, 36, 78),
            radar: [0.99, 0.72, 0.98, 0.95, 1.00],
            row: 0,
            col: 1,
            is_aux: true,
            default_thinking: ThinkingLevel::Medium,
            speed_hint: "Híbrido Pro",
        },
        GeminiElementSpec {
            model_id: "gemini-3.5-flash-lite",
            symbol: "FL3.5",
            atomic_num: 0,
            title: "Flash-Lite 3.5",
            badge: "AUX · LOW COST",
            tags: ["Bajo coste", "Alto flujo", "1M Ctx"],
            color: Color32::from_rgb(245, 194, 72),
            color_dim: Color32::from_rgb(72, 54, 18),
            radar: [0.58, 0.99, 0.68, 0.72, 1.00],
            row: 1,
            col: 0,
            is_aux: true,
            default_thinking: ThinkingLevel::Low,
            speed_hint: "Instantáneo",
        },
        GeminiElementSpec {
            model_id: "gemini-3.1-flash-lite",
            symbol: "FL3.1",
            atomic_num: 0,
            title: "Flash-Lite 3.1",
            badge: "AUX · ULTRA FAST",
            tags: ["Ligero", "Baja latencia", "1M Ctx"],
            color: Color32::from_rgb(94, 218, 206),
            color_dim: Color32::from_rgb(20, 62, 60),
            radar: [0.50, 1.00, 0.60, 0.68, 1.00],
            row: 1,
            col: 1,
            is_aux: true,
            default_thinking: ThinkingLevel::Low,
            speed_hint: "Instantáneo",
        },
    ];
    SPECS
}

fn find_spec(model_id: &str) -> &'static GeminiElementSpec {
    let specs = gemini_element_specs();
    specs
        .iter()
        .find(|s| s.model_id == model_id)
        .unwrap_or(&specs[1]) // default Helium
}

/// Real periodic-table symbol grid (7 rows x 18 cols) for authentic mechanical keyboard look
const PERIODIC_GRID: [[&str; 18]; 7] = [
    ["H", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "He"],
    ["Li", "Be", "", "", "", "", "", "", "", "", "", "", "B", "C", "N", "O", "F", "Ne"],
    ["Na", "Mg", "", "", "", "", "", "", "", "", "", "", "Al", "Si", "P", "S", "Cl", "Ar"],
    ["K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge", "As", "Se", "Br", "Kr"],
    ["Rb", "Sr", "Y", "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd", "In", "Sn", "Sb", "Te", "I", "Xe"],
    ["Cs", "Ba", "La", "Hf", "Ta", "W", "Re", "Os", "Ir", "Pt", "Au", "Hg", "Tl", "Pb", "Bi", "Po", "At", "Rn"],
    ["Fr", "Ra", "Ac", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh", "Fl", "Mc", "Lv", "Ts", "Og"],
];

fn level_intensity(level: ThinkingLevel) -> (f32, f32, &'static str) {
    match level {
        ThinkingLevel::Low => (0.35, 0.9, "Pulso calmado · baja latencia"),
        ThinkingLevel::Medium => (0.60, 1.8, "Onda armónica · equilibrado"),
        ThinkingLevel::High => (0.85, 3.0, "Flujo plasma · alta precisión"),
        ThinkingLevel::Extra => (1.15, 4.6, "Sobrecarga máxima · razonamiento profundo"),
    }
}

/// Draws a unique, literal visual icon representing each Gemini element/material
/// with an animation driven distinctly by the active `ThinkingLevel`.
pub fn draw_element_literal_icon(
    painter: &egui::Painter,
    rect: Rect,
    model_id: &str,
    color: Color32,
    level: ThinkingLevel,
    t: f32,
) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.44;
    let (energy, speed, _) = level_intensity(level);
    let anim = t * speed;

    // Subtle energy halo modulated by reasoning level
    let halo_alpha = (28.0 + 28.0 * energy * (0.6 + 0.4 * (anim * 1.3).sin())).clamp(18.0, 95.0) as u8;
    painter.circle_filled(
        c,
        r * (0.95 + 0.14 * (anim * 1.1).sin()),
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), halo_alpha),
    );

    match model_id {
        "gemini-4-hydrogen" => {
            // Literal Hydrogen: diatomic H-H bonded spheres + lone orbiting electron cloud
            let wobble = (anim * 0.8).sin() * 0.15;
            let a = anim * 0.65 + wobble;
            let sep = r * 0.34;
            let h1 = Pos2::new(c.x - sep * a.cos(), c.y - sep * a.sin());
            let h2 = Pos2::new(c.x + sep * a.cos(), c.y + sep * a.sin());
            painter.line_segment(
                [h1, h2],
                Stroke::new((r * 0.12).max(1.4), Color32::from_rgb(190, 240, 255)),
            );
            painter.circle_filled(h1, r * 0.25, color);
            painter.circle_filled(h2, r * 0.25, Color32::from_rgb(165, 232, 255));
            painter.circle_filled(Pos2::new(h1.x - r * 0.07, h1.y - r * 0.07), r * 0.08, Color32::WHITE);
            painter.circle_stroke(
                c,
                r * 0.78,
                Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 140)),
            );
            let e_pos = Pos2::new(c.x + r * 0.78 * (anim * 1.2).cos(), c.y + r * 0.78 * (anim * 1.2).sin());
            painter.circle_filled(e_pos, (r * 0.11).max(2.0), Color32::WHITE);
        }
        "gemini-helium" => {
            // Literal Helium: noble-gas dual-electron glowing orbital shells (like Image 4 green atom)
            for tilt in [-0.55_f32, 0.55_f32] {
                let (st, ct) = tilt.sin_cos();
                let segs = 24usize;
                let mut pts = Vec::with_capacity(segs + 1);
                for i in 0..=segs {
                    let ang = (i as f32 / segs as f32) * TAU;
                    let lx = r * 0.88 * ang.cos();
                    let ly = r * 0.36 * ang.sin();
                    pts.push(Pos2::new(c.x + lx * ct - ly * st, c.y + lx * st + ly * ct));
                }
                painter.add(egui::Shape::line(
                    pts,
                    Stroke::new((r * 0.08).max(1.3), color),
                ));
                let ea = anim * (if tilt > 0.0 { 1.4 } else { -1.2 });
                let lx = r * 0.88 * ea.cos();
                let ly = r * 0.36 * ea.sin();
                let ep = Pos2::new(c.x + lx * ct - ly * st, c.y + lx * st + ly * ct);
                painter.circle_filled(ep, (r * 0.11).max(2.1), Color32::from_rgb(228, 255, 244));
            }
            // Bright noble-gas nucleus
            painter.circle_filled(c, r * 0.24, Color32::from_rgb(210, 255, 236));
            painter.circle_stroke(c, r * 0.30, Stroke::new(1.4_f32, color));
        }
        "gemini-4-carbon" => {
            // Literal Carbon: crystalline hexagonal graphene / diamond facet lattice
            let rot = anim * 0.28;
            let mut outer = Vec::with_capacity(6);
            let mut inner = Vec::with_capacity(6);
            for i in 0..6 {
                let a = rot + (i as f32) * (TAU / 6.0);
                outer.push(Pos2::new(c.x + r * 0.82 * a.cos(), c.y + r * 0.82 * a.sin()));
                inner.push(Pos2::new(c.x + r * 0.38 * (a + PI / 6.0).cos(), c.y + r * 0.38 * (a + PI / 6.0).sin()));
            }
            painter.add(egui::Shape::convex_polygon(
                outer.clone(),
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 65),
                Stroke::new((r * 0.09).max(1.4), color),
            ));
            for i in 0..6 {
                painter.line_segment(
                    [outer[i], inner[i]],
                    Stroke::new(1.1_f32, Color32::from_rgb(160, 210, 255)),
                );
                painter.line_segment(
                    [inner[i], inner[(i + 1) % 6]],
                    Stroke::new(1.1_f32, Color32::from_rgb(205, 230, 255)),
                );
                painter.circle_filled(outer[i], (r * 0.09).max(1.7), Color32::WHITE);
            }
        }
        "gemini-4-neon" => {
            // Literal Neon: glowing bent glass discharge tube coil with plasma pulse
            let mut tube = Vec::with_capacity(28);
            for i in 0..=27 {
                let u = i as f32 / 27.0;
                let ang = u * TAU * 1.15 - PI * 0.55;
                let rad = r * (0.42 + 0.34 * (u * PI).sin());
                tube.push(Pos2::new(c.x + rad * ang.cos(), c.y + rad * ang.sin()));
            }
            painter.add(egui::Shape::line(
                tube.clone(),
                Stroke::new(
                    (r * 0.28).max(3.6),
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 120),
                ),
            ));
            painter.add(egui::Shape::line(
                tube,
                Stroke::new((r * 0.12).max(1.8), Color32::from_rgb(255, 224, 200)),
            ));
            let pulse_a = anim * 1.5;
            let sp = Pos2::new(c.x + r * 0.62 * pulse_a.cos(), c.y + r * 0.62 * pulse_a.sin());
            painter.circle_filled(sp, (r * 0.13).max(2.2), Color32::from_rgb(255, 240, 220));
        }
        "orchestrator-neon" | "orchestrator-carbon" => {
            // Dual interlocking planetary conductor rings (planner -> executor)
            let p1 = Pos2::new(c.x - r * 0.26, c.y);
            let p2 = Pos2::new(c.x + r * 0.26, c.y);
            painter.circle_stroke(p1, r * 0.48, Stroke::new(1.8_f32, color));
            painter.circle_stroke(p2, r * 0.48, Stroke::new(1.8_f32, Color32::from_rgb(56, 224, 162)));
            let o1 = Pos2::new(p1.x + r * 0.48 * anim.cos(), p1.y + r * 0.48 * anim.sin());
            let o2 = Pos2::new(p2.x + r * 0.48 * (-anim).cos(), p2.y + r * 0.48 * (-anim).sin());
            painter.circle_filled(o1, (r * 0.11).max(2.0), Color32::WHITE);
            painter.circle_filled(o2, (r * 0.11).max(2.0), Color32::WHITE);
        }
        _ => {
            // Flash-Lite: stepped high-voltage bolt inside translucent speed prism
            let top = Pos2::new(c.x, c.y - r * 0.85);
            let right = Pos2::new(c.x + r * 0.72, c.y);
            let bot = Pos2::new(c.x, c.y + r * 0.85);
            let left = Pos2::new(c.x - r * 0.72, c.y);
            painter.add(egui::Shape::convex_polygon(
                vec![top, right, bot, left],
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 55),
                Stroke::new(1.3_f32, color),
            ));
            let jitter = ((anim * 4.0).sin()) * r * 0.04 * energy;
            let bolt = vec![
                Pos2::new(c.x + r * 0.14 + jitter, c.y - r * 0.56),
                Pos2::new(c.x - r * 0.28 + jitter, c.y + r * 0.04),
                Pos2::new(c.x + r * 0.06 + jitter, c.y + r * 0.04),
                Pos2::new(c.x - r * 0.14 + jitter, c.y + r * 0.58),
            ];
            painter.add(egui::Shape::line(bolt, Stroke::new((r * 0.16).max(2.0), Color32::from_rgb(255, 250, 224))));
        }
    }

    // Extra reasoning overdrive ring bursts when level == Extra
    if level == ThinkingLevel::Extra {
        let burst_r = r * (0.85 + 0.30 * (anim * 0.9).fract());
        let alpha = ((1.0 - (anim * 0.9).fract()) * 140.0) as u8;
        painter.circle_stroke(
            c,
            burst_r,
            Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)),
        );
    }
}

/// Unique waveform / energy animation distinctive to each `ThinkingLevel`.
fn draw_reasoning_visualizer(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
    level: ThinkingLevel,
    t: f32,
) {
    painter.rect_filled(rect, Rounding::same(8.0), Color32::from_rgb(8, 12, 18));
    painter.rect_stroke(
        rect,
        Rounding::same(8.0),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 80)),
    );

    let (energy, speed, caption) = level_intensity(level);
    let cy = rect.center().y - 4.0;
    let bars = match level {
        ThinkingLevel::Low => 18usize,
        ThinkingLevel::Medium => 26usize,
        ThinkingLevel::High => 32usize,
        ThinkingLevel::Extra => 38usize,
    };
    let pad_x = 12.0_f32;
    let usable_w = (rect.width() - pad_x * 2.0).max(20.0);
    let step = usable_w / bars as f32;
    let max_h = (rect.height() * 0.36).max(6.0);

    for i in 0..bars {
        let u = i as f32 / (bars - 1).max(1) as f32;
        let env = (u * PI).sin();
        let wave = match level {
            ThinkingLevel::Low => ((u * 4.5 + t * speed).sin() * 0.5 + 0.5) * 0.55,
            ThinkingLevel::Medium => {
                (((u * 9.0 - t * speed).sin() * 0.5 + 0.5) * 0.72)
                    + ((u * 3.0 + t * speed * 0.6).cos() * 0.18)
            }
            ThinkingLevel::High => {
                ((u * 14.0 - t * speed).sin().abs() * 0.75)
                    + ((u * 6.0 + t * speed * 1.4).sin().abs() * 0.35)
            }
            ThinkingLevel::Extra => {
                ((u * 22.0 - t * speed).sin().abs() * 0.85)
                    + ((u * 11.0 + t * speed * 1.9).cos().abs() * 0.45)
            }
        };
        let bh = (2.0 + wave.clamp(0.1, 1.3) * env * max_h * energy.min(1.1)).min(rect.height() * 0.76);
        let x = rect.left() + pad_x + i as f32 * step;
        let bar_col = Color32::from_rgba_unmultiplied(
            color.r(),
            color.g(),
            color.b(),
            (130.0 + env * 125.0).clamp(110.0, 255.0) as u8,
        );
        painter.line_segment(
            [Pos2::new(x, cy - bh * 0.5), Pos2::new(x, cy + bh * 0.5)],
            Stroke::new((step * 0.48).clamp(1.6, 3.6), bar_col),
        );
    }

    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 8.0),
        egui::Align2::CENTER_BOTTOM,
        caption,
        FontId::proportional(9.8),
        Color32::from_rgb(176, 188, 206),
    );
}

fn draw_radar_chart(painter: &egui::Painter, rect: Rect, values: [f32; 5], color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.36;
    let labels = ["Razon.", "Vel.", "Cód.", "Mult.", "Ctx"];

    for ring in [0.5_f32, 1.0_f32] {
        let mut pts = Vec::with_capacity(5);
        for i in 0..5 {
            let a = -PI * 0.5 + (i as f32) * (TAU / 5.0);
            pts.push(Pos2::new(c.x + r * ring * a.cos(), c.y + r * ring * a.sin()));
        }
        painter.add(egui::Shape::closed_line(
            pts,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(110, 126, 150, 80)),
        ));
    }

    let mut data_pts = Vec::with_capacity(5);
    for (i, &val) in values.iter().enumerate() {
        let a = -PI * 0.5 + (i as f32) * (TAU / 5.0);
        let p = Pos2::new(c.x + r * val.clamp(0.15, 1.0) * a.cos(), c.y + r * val.clamp(0.15, 1.0) * a.sin());
        data_pts.push(p);
        let lp = Pos2::new(c.x + (r + 14.0) * a.cos(), c.y + (r + 11.0) * a.sin());
        painter.text(lp, egui::Align2::CENTER_CENTER, labels[i], FontId::proportional(9.2), Color32::from_rgb(156, 168, 188));
    }
    painter.add(egui::Shape::convex_polygon(
        data_pts,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 65),
        Stroke::new(1.5_f32, color),
    ));
}

pub fn render_gemini_periodic_menu(app: &mut OrbitApp, ctx: &egui::Context) {
    let p = app.palette();
    let t = ctx.input(|i| i.time as f32);
    let specs = gemini_element_specs();
    let active_spec = find_spec(&app.state.provider.model);
    let active_level = app.state.provider.thinking_level;
    let m = app.active_session().metrics.clone();

    let mut close_menu = false;
    let mut picked_model: Option<(&'static str, Option<ThinkingLevel>)> = None;
    let mut picked_level: Option<ThinkingLevel> = None;
    let mut trigger_refresh = false;
    let mut open_usage = false;

    let screen_w = ctx.screen_rect().width();
    let panel_w = (screen_w - 36.0).clamp(620.0, 910.0);

    let panel_frame = egui::Frame::none()
        .fill(Color32::from_rgba_unmultiplied(12, 16, 23, 248))
        .stroke(Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(active_spec.color.r(), active_spec.color.g(), active_spec.color.b(), 120)))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::same(12.0));

    egui::Window::new("gemini_periodic_selector")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .frame(panel_frame)
        .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(18.0, -52.0))
        .show(ctx, |ui| {
            ui.set_width(panel_w - 24.0);

            // Header bar
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("TABLA PERIÓDICA · GEMINI API")
                        .size(11.0)
                        .strong()
                        .color(active_spec.color),
                );
                ui.label(
                    RichText::new("· Selecciona un elemento iluminado")
                        .size(10.8)
                        .color(Color32::from_rgb(154, 166, 184)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("×").clicked() {
                        close_menu = true;
                    }
                    if ui.small_button("Uso").clicked() {
                        open_usage = true;
                    }
                    if ui
                        .add_enabled(
                            app.model_fetch_rx.is_none(),
                            egui::Button::new("Refrescar").small(),
                        )
                        .clicked()
                    {
                        trigger_refresh = true;
                    }
                });
            });
            ui.add_space(8.0);

            let spec_w = 186.0_f32;
            let tele_w = 166.0_f32;
            let board_w = (panel_w - 24.0 - spec_w - tele_w - 20.0).max(280.0);

            ui.horizontal_top(|ui| {
                // LEFT PANEL: MOD-01 // SPEC
                ui.allocate_ui_with_layout(
                    Vec2::new(spec_w, 294.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::Frame::none()
                            .fill(Color32::from_rgb(18, 23, 32))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 54, 70)))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(spec_w - 22.0);
                                    ui.set_min_height(272.0);
                                    ui.label(RichText::new("MOD-01 // SPEC").size(9.5).strong().color(Color32::from_rgb(138, 152, 174)));
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        egui::Frame::none()
                                            .fill(active_spec.color_dim)
                                            .stroke(Stroke::new(1.0_f32, active_spec.color))
                                            .rounding(Rounding::same(4.0))
                                            .inner_margin(egui::Margin::symmetric(5.0, 1.5))
                                            .show(ui, |ui| {
                                                ui.label(RichText::new(active_spec.badge).size(8.8).strong().color(active_spec.color));
                                            });
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        let (ir, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                                        draw_element_literal_icon(ui.painter(), ir, active_spec.model_id, active_spec.color, active_level, t);
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(active_spec.title).strong().size(13.5).color(Color32::from_rgb(240, 245, 252)));
                                            ui.label(RichText::new(active_spec.speed_hint).size(10.5).color(active_spec.color));
                                        });
                                    });
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for tag in active_spec.tags {
                                            egui::Frame::none()
                                                .fill(Color32::from_rgb(26, 33, 45))
                                                .rounding(Rounding::same(4.0))
                                                .inner_margin(egui::Margin::symmetric(4.5, 1.5))
                                                .show(ui, |ui| {
                                                    ui.label(RichText::new(tag).size(9.3).color(Color32::from_rgb(186, 196, 214)));
                                                });
                                        }
                                    });
                                    ui.add_space(4.0);
                                    let (rr, _) = ui.allocate_exact_size(Vec2::new(spec_w - 24.0, 118.0), Sense::hover());
                                    draw_radar_chart(ui.painter(), rr, active_spec.radar, active_spec.color);

                                    ui.add_space(4.0);
                                    ui.label(RichText::new("Nivel de razonamiento").size(9.8).color(Color32::from_rgb(156, 168, 188)));
                                    ui.add_space(2.0);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 3.0;
                                        for lvl in [ThinkingLevel::Low, ThinkingLevel::Medium, ThinkingLevel::High, ThinkingLevel::Extra] {
                                            let sel = active_level == lvl;
                                            let lbl = match lvl {
                                                ThinkingLevel::Low => "Low",
                                                ThinkingLevel::Medium => "Med",
                                                ThinkingLevel::High => "High",
                                                ThinkingLevel::Extra => "Extra",
                                            };
                                            let b = egui::Button::new(
                                                RichText::new(lbl).size(10.0).strong().color(if sel { Color32::from_rgb(10, 14, 20) } else { Color32::from_rgb(188, 198, 214) }),
                                            )
                                            .fill(if sel { active_spec.color } else { Color32::from_rgb(26, 33, 45) })
                                            .stroke(Stroke::new(1.0_f32, if sel { active_spec.color } else { Color32::from_rgb(48, 58, 76) }))
                                            .rounding(Rounding::same(5.0))
                                            .min_size(Vec2::new(36.0, 22.0));
                                            if ui.add(b).clicked() {
                                                picked_level = Some(lvl);
                                            }
                                        }
                                    });
                                });
                            });
                    },
                );

                ui.add_space(10.0);

                // CENTER PANEL: PRISM-118 PERIODIC KEYBOARD + RECESSED OLED SCREEN + AUX PAD
                ui.allocate_ui_with_layout(
                    Vec2::new(board_w, 294.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::Frame::none()
                            .fill(Color32::from_rgb(16, 20, 28))
                            .stroke(Stroke::new(1.4_f32, Color32::from_rgb(56, 68, 88)))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(board_w - 22.0);
                                    ui.set_min_height(272.0);

                                    // Top recessed OLED screen inside keyboard bezel (matching Image 4!)
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(9, 14, 18))
                                        .stroke(Stroke::new(1.2_f32, active_spec.color))
                                        .rounding(Rounding::same(8.0))
                                        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let (icon_r, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                                                draw_element_literal_icon(
                                                    ui.painter(),
                                                    icon_r,
                                                    active_spec.model_id,
                                                    active_spec.color,
                                                    active_level,
                                                    t,
                                                );
                                                ui.add_space(6.0);
                                                ui.vertical(|ui| {
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} · {}",
                                                            active_spec.symbol, active_level.label()
                                                        ))
                                                        .size(10.0)
                                                        .strong()
                                                        .color(active_spec.color),
                                                    );
                                                    ui.label(
                                                        RichText::new(active_spec.title)
                                                            .size(16.0)
                                                            .strong()
                                                            .color(Color32::from_rgb(244, 248, 255)),
                                                    );
                                                    ui.label(
                                                        RichText::new(level_intensity(active_level).2)
                                                            .size(9.8)
                                                            .color(Color32::from_rgb(164, 178, 198)),
                                                    );
                                                });
                                            });
                                        });

                                    ui.add_space(8.0);

                                    // 18-column Periodic Keycap Matrix
                                    let avail_grid_w = board_w - 24.0;
                                    let key_gap = 2.5_f32;
                                    let key_w = ((avail_grid_w - key_gap * 17.0) / 18.0).clamp(16.0, 29.0);
                                    let key_h = 22.0_f32;

                                    let (grid_rect, _) = ui.allocate_exact_size(
                                        Vec2::new(key_w * 18.0 + key_gap * 17.0, key_h * 7.0 + key_gap * 6.0),
                                        Sense::hover(),
                                    );
                                    for (r_idx, row) in PERIODIC_GRID.iter().enumerate() {
                                        for (c_idx, sym) in row.iter().enumerate() {
                                            if sym.is_empty() {
                                                continue;
                                            }
                                            let kx = grid_rect.left() + c_idx as f32 * (key_w + key_gap);
                                            let ky = grid_rect.top() + r_idx as f32 * (key_h + key_gap);
                                            let krect = Rect::from_min_size(Pos2::new(kx, ky), Vec2::new(key_w, key_h));

                                            let spec_opt = specs.iter().find(|s| !s.is_aux && s.symbol == *sym);
                                            if let Some(sp) = spec_opt {
                                                let is_sel = app.state.provider.model == sp.model_id;
                                                let pulse = 0.78 + 0.22 * (t * 2.8 + c_idx as f32).sin();
                                                let fill = if is_sel {
                                                    sp.color
                                                } else {
                                                    Color32::from_rgba_unmultiplied(sp.color.r(), sp.color.g(), sp.color.b(), (135.0 * pulse) as u8)
                                                };
                                                let stroke_col = if is_sel { Color32::WHITE } else { sp.color };
                                                // Soft under-key glow
                                                if is_sel {
                                                    ui.painter().rect_filled(
                                                        krect.expand(2.5),
                                                        Rounding::same(5.0),
                                                        Color32::from_rgba_unmultiplied(sp.color.r(), sp.color.g(), sp.color.b(), 75),
                                                    );
                                                }
                                                ui.painter().rect_filled(krect, Rounding::same(4.0), fill);
                                                ui.painter().rect_stroke(krect, Rounding::same(4.0), Stroke::new(1.2_f32, stroke_col));
                                                let txt_col = if is_sel { Color32::from_rgb(12, 16, 22) } else { Color32::WHITE };
                                                ui.painter().text(
                                                    krect.center(),
                                                    egui::Align2::CENTER_CENTER,
                                                    sym,
                                                    FontId::proportional(10.8),
                                                    txt_col,
                                                );
                                                let resp = ui.interact(krect, ui.id().with(sp.model_id), Sense::click());
                                                if resp.on_hover_text(format!("{} ({})", sp.title, sp.speed_hint)).clicked() {
                                                    let lvl = if is_sel { None } else { Some(sp.default_thinking) };
                                                    picked_model = Some((sp.model_id, lvl));
                                                }
                                            } else {
                                                // Dark anodized inactive periodic keycap
                                                ui.painter().rect_filled(krect, Rounding::same(3.0), Color32::from_rgb(24, 29, 38));
                                                ui.painter().rect_stroke(krect, Rounding::same(3.0), Stroke::new(0.8_f32, Color32::from_rgb(42, 50, 64)));
                                                ui.painter().text(
                                                    krect.center(),
                                                    egui::Align2::CENTER_CENTER,
                                                    sym,
                                                    FontId::proportional(8.2),
                                                    Color32::from_rgb(112, 124, 144),
                                                );
                                            }
                                        }
                                    }

                                    ui.add_space(6.0);
                                    // AUX Mini-Pad (Orchestrator & Flash-Lite)
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("AUX").size(9.0).strong().color(Color32::from_rgb(132, 146, 168)));
                                        ui.spacing_mut().item_spacing.x = 5.0;
                                        for sp in specs.iter().filter(|s| s.is_aux) {
                                            let is_sel = app.state.provider.model == sp.model_id;
                                            let btn = egui::Button::new(
                                                RichText::new(sp.symbol)
                                                    .size(9.8)
                                                    .strong()
                                                    .color(if is_sel { Color32::from_rgb(12, 16, 22) } else { sp.color }),
                                            )
                                            .fill(if is_sel { sp.color } else { sp.color_dim })
                                            .stroke(Stroke::new(1.0_f32, if is_sel { Color32::WHITE } else { sp.color }))
                                            .rounding(Rounding::same(5.0))
                                            .min_size(Vec2::new(62.0, 22.0));
                                            if ui.add(btn).on_hover_text(sp.title).clicked() {
                                                let lvl = if is_sel { None } else { Some(sp.default_thinking) };
                                                picked_model = Some((sp.model_id, lvl));
                                            }
                                        }
                                    });
                                });
                            });
                    },
                );

                ui.add_space(10.0);

                // RIGHT PANEL: MOD-02 // TELEMETRY + UNIQUE REASONING ANIMATION
                ui.allocate_ui_with_layout(
                    Vec2::new(tele_w, 294.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::Frame::none()
                            .fill(Color32::from_rgb(18, 23, 32))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 54, 70)))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(tele_w - 22.0);
                                    ui.set_min_height(272.0);
                                    ui.label(RichText::new("MOD-02 // TELEMETRY").size(9.5).strong().color(Color32::from_rgb(138, 152, 174)));
                                    ui.add_space(6.0);
                                    ui.label(RichText::new("1M").size(22.0).strong().color(Color32::from_rgb(240, 245, 252)));
                                    ui.label(
                                        RichText::new(format!("{} / {} tok", m.prompt_tokens, m.context_window))
                                            .size(9.8)
                                            .color(Color32::from_rgb(154, 168, 190)),
                                    );
                                    ui.add_space(6.0);
                                    let bar = ui.allocate_exact_size(Vec2::new(tele_w - 24.0, 6.0), Sense::hover()).0;
                                    ui.painter().rect_filled(bar, Rounding::same(3.0), Color32::from_rgb(30, 38, 52));
                                    let fill_w = (bar.width() * (m.context_pct / 100.0).clamp(0.03, 1.0)).max(4.0);
                                    ui.painter().rect_filled(
                                        Rect::from_min_size(bar.min, Vec2::new(fill_w, bar.height())),
                                        Rounding::same(3.0),
                                        active_spec.color,
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Caché:").size(10.5).color(p.text_muted));
                                        ui.label(RichText::new(format!("{:.1}%", m.cache_hit_pct)).size(10.5).strong().color(active_spec.color));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("Velocidad:").size(10.5).color(p.text_muted));
                                        ui.label(RichText::new(format!("{:.1} tok/s", m.tokens_per_sec)).size(10.5).strong().color(Color32::from_rgb(240, 245, 252)));
                                    });
                                    ui.add_space(10.0);
                                    ui.label(RichText::new(format!("Energía · {}", active_level.label())).size(9.8).strong().color(active_spec.color));
                                    ui.add_space(4.0);
                                    let (vr, _) = ui.allocate_exact_size(Vec2::new(tele_w - 24.0, 108.0), Sense::hover());
                                    draw_reasoning_visualizer(ui.painter(), vr, active_spec.color, active_level, t);
                                });
                            });
                    },
                );
            });

            // Optional extra models discovered directly from the user's Gemini API key
            let known_ids: Vec<&str> = specs.iter().map(|s| s.model_id).collect();
            let extras: Vec<String> = app
                .fetched_models
                .iter()
                .filter(|id| !known_ids.contains(&id.as_str()))
                .cloned()
                .collect();
            if !extras.is_empty() {
                ui.add_space(6.0);
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Otros en tu API:").size(10.0).color(p.text_muted));
                    for id in extras.iter().take(6) {
                        if ui.selectable_label(app.state.provider.model == *id, id).clicked() {
                            app.state.provider.model = id.clone();
                            app.persist();
                            close_menu = true;
                        }
                    }
                });
            }
        });

    if let Some((id, lvl_opt)) = picked_model {
        app.state.provider.model = id.to_string();
        if let Some(lvl) = lvl_opt {
            app.state.provider.thinking_level = lvl;
        }
        app.persist();
    }
    if let Some(lvl) = picked_level {
        app.state.provider.thinking_level = lvl;
        app.persist();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gemini_periodic_table_positions_are_valid() {
        for sp in gemini_element_specs() {
            if !sp.is_aux {
                assert!(sp.row < 7 && sp.col < 18, "invalid grid pos for {}", sp.symbol);
                assert_eq!(PERIODIC_GRID[sp.row][sp.col], sp.symbol);
            }
        }
    }
}
