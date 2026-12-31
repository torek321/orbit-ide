use std::f32::consts::{PI, TAU};

use eframe::egui::{self, Color32, FontId, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

use crate::types::{ProviderKind, ThinkingLevel};
use crate::ui::OrbitApp;

#[derive(Clone, Copy)]
pub struct GeminiElementSpec {
    pub model_id: &'static str,
    pub provider: ProviderKind,
    pub symbol: &'static str,
    pub atomic_num: u8,
    pub title: &'static str,
    pub oled_eyebrow: &'static str,
    pub oled_pill: &'static str,
    pub badge: &'static str,
    pub crystal_name: &'static str,
    pub tags: [&'static str; 3],
    pub color: Color32,
    pub color_hi: Color32,
    pub color_side: Color32,
    pub color_dim: Color32,
    /// Relative radar values [AA, Term, Cienc., SWE, Vel.] in 0.0..=1.0
    pub radar: [f32; 5],
    /// Reference benchmarks shown in MOD-01 (AA v5, TermBench %, HLE-D %, SWE-Pro %, tok/s)
    pub bench_aa: f32,
    pub bench_term: f32,
    pub bench_hle: f32,
    pub bench_swe: f32,
    pub bench_tps: f32,
    pub row: usize,
    pub col: usize,
    pub is_aux: bool,
    pub default_thinking: ThinkingLevel,
}

pub fn gemini_element_specs() -> &'static [GeminiElementSpec] {
    const SPECS: &[GeminiElementSpec] = &[
        GeminiElementSpec {
            model_id: "gemini-4-hydrogen",
            provider: ProviderKind::Gemini,
            symbol: "H",
            atomic_num: 1,
            title: "Gemini Hydrogen",
            oled_eyebrow: "+ GEMINI · 01 HYDROGEN",
            oled_pill: "● HI-FI · ICE",
            badge: "1 H · CYAN · BALANCED",
            crystal_name: "Ice-Hydrogen",
            tags: ["Ligero", "1M Ctx", "General"],
            color: Color32::from_rgb(104, 198, 255),
            color_hi: Color32::from_rgb(176, 228, 255),
            color_side: Color32::from_rgb(44, 108, 152),
            color_dim: Color32::from_rgb(18, 44, 64),
            radar: [0.68, 0.72, 0.70, 0.74, 0.88],
            bench_aa: 38.0,
            bench_term: 24.8,
            bench_hle: 33.2,
            bench_swe: 58.6,
            bench_tps: 162.0,
            row: 0,
            col: 0,
            is_aux: false,
            default_thinking: ThinkingLevel::High,
        },
        GeminiElementSpec {
            model_id: "gemini-helium",
            provider: ProviderKind::Gemini,
            symbol: "He",
            atomic_num: 2,
            title: "Gemini Helium",
            oled_eyebrow: "+ GEMINI · 02 HELIUM",
            oled_pill: "● HI-FI · EMERALD",
            badge: "2 HE · EMERALD · FAST",
            crystal_name: "Emerald-Jade",
            tags: ["Ejecución ágil", "1M Rápido", "Iteración"],
            color: Color32::from_rgb(46, 230, 166),
            color_hi: Color32::from_rgb(138, 238, 206),
            color_side: Color32::from_rgb(24, 118, 92),
            color_dim: Color32::from_rgb(16, 48, 39),
            radar: [0.46, 0.48, 0.56, 0.68, 0.62],
            bench_aa: 41.0,
            bench_term: 26.4,
            bench_hle: 36.6,
            bench_swe: 63.2,
            bench_tps: 195.0,
            row: 0,
            col: 17,
            is_aux: false,
            default_thinking: ThinkingLevel::Low,
        },
        GeminiElementSpec {
            model_id: "gemini-4-carbon",
            provider: ProviderKind::Gemini,
            symbol: "C",
            atomic_num: 6,
            title: "Gemini Carbon",
            oled_eyebrow: "+ GEMINI · 06 CARBON",
            oled_pill: "● FRONTIER · COBALT",
            badge: "6 C · SAPPHIRE · FRONTIER",
            crystal_name: "Sapphire-Carbon",
            tags: ["Razonamiento", "1M Ctx", "Arquitectura"],
            color: Color32::from_rgb(66, 134, 255),
            color_hi: Color32::from_rgb(132, 180, 255),
            color_side: Color32::from_rgb(26, 66, 146),
            color_dim: Color32::from_rgb(16, 36, 72),
            radar: [0.96, 0.86, 0.94, 0.95, 0.52],
            bench_aa: 74.0,
            bench_term: 61.2,
            bench_hle: 58.4,
            bench_swe: 79.8,
            bench_tps: 68.0,
            row: 1,
            col: 13,
            is_aux: false,
            default_thinking: ThinkingLevel::Medium,
        },
        GeminiElementSpec {
            model_id: "gemini-4-neon",
            provider: ProviderKind::Gemini,
            symbol: "Ne",
            atomic_num: 10,
            title: "Gemini Neon",
            oled_eyebrow: "+ GEMINI · 10 NEON",
            oled_pill: "● PRO · EMBER",
            badge: "10 NE · PLASMA · PRO",
            crystal_name: "Ember-Neon",
            tags: ["Alta inteligencia", "1M Ctx", "Fin a fin"],
            color: Color32::from_rgb(242, 96, 60),
            color_hi: Color32::from_rgb(255, 152, 122),
            color_side: Color32::from_rgb(142, 46, 26),
            color_dim: Color32::from_rgb(68, 26, 18),
            radar: [0.90, 0.88, 0.84, 0.92, 0.78],
            bench_aa: 68.0,
            bench_term: 54.8,
            bench_hle: 52.1,
            bench_swe: 76.4,
            bench_tps: 118.0,
            row: 1,
            col: 17,
            is_aux: false,
            default_thinking: ThinkingLevel::High,
        },
        // AUX-06 keypad (matches reference layout: ORCH, Opus, Sonnet + 3 dark ◇ utility slots)
        GeminiElementSpec {
            model_id: "orchestrator-neon",
            provider: ProviderKind::Gemini,
            symbol: "ORCH",
            atomic_num: 0,
            title: "Orchestrator (Neon)",
            oled_eyebrow: "+ AUX-06 · ORCHESTRATOR",
            oled_pill: "● MULTI · VIOLET",
            badge: "AUX · PLANNER + EXEC",
            crystal_name: "Amethyst-Sync",
            tags: ["Neon → Helium", "Delegado", "1M Ctx"],
            color: Color32::from_rgb(138, 102, 248),
            color_hi: Color32::from_rgb(184, 158, 255),
            color_side: Color32::from_rgb(68, 46, 138),
            color_dim: Color32::from_rgb(36, 26, 66),
            radar: [0.92, 0.84, 0.86, 0.94, 0.80],
            bench_aa: 71.0,
            bench_term: 58.0,
            bench_hle: 53.5,
            bench_swe: 80.2,
            bench_tps: 140.0,
            row: 0,
            col: 0,
            is_aux: true,
            default_thinking: ThinkingLevel::High,
        },
        GeminiElementSpec {
            model_id: "claude-opus-5-5",
            provider: ProviderKind::Anthropic,
            symbol: "Opus",
            atomic_num: 0,
            title: "Claude Opus 5.5",
            oled_eyebrow: "+ AUX-06 · ANTHROPIC",
            oled_pill: "● OPUS · FROST",
            badge: "AUX · OPUS · ANTHROPIC",
            crystal_name: "Arctic-Quartz",
            tags: ["Razonamiento", "200K Ctx", "Anthropic"],
            color: Color32::from_rgb(112, 198, 224),
            color_hi: Color32::from_rgb(182, 232, 248),
            color_side: Color32::from_rgb(48, 102, 122),
            color_dim: Color32::from_rgb(24, 48, 58),
            radar: [0.94, 0.88, 0.90, 0.96, 0.56],
            bench_aa: 72.0,
            bench_term: 56.4,
            bench_hle: 51.0,
            bench_swe: 78.4,
            bench_tps: 64.0,
            row: 0,
            col: 1,
            is_aux: true,
            default_thinking: ThinkingLevel::Medium,
        },
        GeminiElementSpec {
            model_id: "claude-3-7-sonnet-latest",
            provider: ProviderKind::Anthropic,
            symbol: "Sonnet",
            atomic_num: 0,
            title: "Claude 3.7 Sonnet",
            oled_eyebrow: "+ AUX-06 · ANTHROPIC",
            oled_pill: "● SONNET · AMBER",
            badge: "AUX · SONNET · ANTHROPIC",
            crystal_name: "Amber-Topaz",
            tags: ["Código ágil", "200K Ctx", "Anthropic"],
            color: Color32::from_rgb(228, 146, 78),
            color_hi: Color32::from_rgb(252, 192, 134),
            color_side: Color32::from_rgb(122, 68, 28),
            color_dim: Color32::from_rgb(58, 34, 18),
            radar: [0.80, 0.82, 0.78, 0.90, 0.76],
            bench_aa: 56.0,
            bench_term: 44.2,
            bench_hle: 42.0,
            bench_swe: 71.8,
            bench_tps: 98.0,
            row: 1,
            col: 0,
            is_aux: true,
            default_thinking: ThinkingLevel::Medium,
        },
        GeminiElementSpec {
            model_id: "orchestrator-carbon",
            provider: ProviderKind::Gemini,
            symbol: "◇",
            atomic_num: 0,
            title: "Orchestrator (Carbon)",
            oled_eyebrow: "+ AUX-06 · ORCHESTRATOR",
            oled_pill: "● PRO · INDIGO",
            badge: "AUX · CARBON + HELIUM",
            crystal_name: "Indigo-Core",
            tags: ["Carbon → Helium", "Arquitectura", "1M Ctx"],
            color: Color32::from_rgb(126, 132, 248),
            color_hi: Color32::from_rgb(176, 182, 255),
            color_side: Color32::from_rgb(54, 58, 134),
            color_dim: Color32::from_rgb(28, 30, 62),
            radar: [0.97, 0.72, 0.95, 0.96, 0.70],
            bench_aa: 76.0,
            bench_term: 62.5,
            bench_hle: 59.0,
            bench_swe: 82.0,
            bench_tps: 92.0,
            row: 1,
            col: 1,
            is_aux: true,
            default_thinking: ThinkingLevel::Medium,
        },
        GeminiElementSpec {
            model_id: "gemini-3.5-flash-lite",
            provider: ProviderKind::Gemini,
            symbol: "◇",
            atomic_num: 0,
            title: "Flash-Lite 3.5",
            oled_eyebrow: "+ AUX-06 · FLASH-LITE",
            oled_pill: "● LITE · GOLD",
            badge: "AUX · LOW COST",
            crystal_name: "Solar-Citrine",
            tags: ["Bajo coste", "Alto flujo", "1M Ctx"],
            color: Color32::from_rgb(238, 190, 74),
            color_hi: Color32::from_rgb(255, 224, 136),
            color_side: Color32::from_rgb(124, 92, 24),
            color_dim: Color32::from_rgb(58, 44, 16),
            radar: [0.40, 0.44, 0.42, 0.50, 0.96],
            bench_aa: 31.0,
            bench_term: 19.6,
            bench_hle: 26.2,
            bench_swe: 49.0,
            bench_tps: 248.0,
            row: 2,
            col: 0,
            is_aux: true,
            default_thinking: ThinkingLevel::Low,
        },
        GeminiElementSpec {
            model_id: "gemini-3.1-flash-lite",
            provider: ProviderKind::Gemini,
            symbol: "◇",
            atomic_num: 0,
            title: "Flash-Lite 3.1",
            oled_eyebrow: "+ AUX-06 · FLASH-LITE",
            oled_pill: "● LITE · TEAL",
            badge: "AUX · ULTRA FAST",
            crystal_name: "Aqua-Beryl",
            tags: ["Ligero", "Baja latencia", "1M Ctx"],
            color: Color32::from_rgb(84, 212, 200),
            color_hi: Color32::from_rgb(154, 238, 230),
            color_side: Color32::from_rgb(36, 108, 102),
            color_dim: Color32::from_rgb(18, 48, 46),
            radar: [0.34, 0.36, 0.36, 0.42, 1.00],
            bench_aa: 27.0,
            bench_term: 16.4,
            bench_hle: 22.8,
            bench_swe: 43.5,
            bench_tps: 280.0,
            row: 2,
            col: 1,
            is_aux: true,
            default_thinking: ThinkingLevel::Low,
        },
    ];
    SPECS
}

fn find_spec(model_id: &str) -> &'static GeminiElementSpec {
    let specs = gemini_element_specs();
    specs
        .iter()
        .find(|s| s.model_id == model_id)
        .unwrap_or(&specs[1])
}

/// Real periodic-table symbol + atomic number grid (7 rows × 18 cols)
const PERIODIC_GRID: [[(&str, u8); 18]; 7] = [
    [("H", 1), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("He", 2)],
    [("Li", 3), ("Be", 4), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("B", 5), ("C", 6), ("N", 7), ("O", 8), ("F", 9), ("Ne", 10)],
    [("Na", 11), ("Mg", 12), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("", 0), ("Al", 13), ("Si", 14), ("P", 15), ("S", 16), ("Cl", 17), ("Ar", 18)],
    [("K", 19), ("Ca", 20), ("Sc", 21), ("Ti", 22), ("V", 23), ("Cr", 24), ("Mn", 25), ("Fe", 26), ("Co", 27), ("Ni", 28), ("Cu", 29), ("Zn", 30), ("Ga", 31), ("Ge", 32), ("As", 33), ("Se", 34), ("Br", 35), ("Kr", 36)],
    [("Rb", 37), ("Sr", 38), ("Y", 39), ("Zr", 40), ("Nb", 41), ("Mo", 42), ("Tc", 43), ("Ru", 44), ("Rh", 45), ("Pd", 46), ("Ag", 47), ("Cd", 48), ("In", 49), ("Sn", 50), ("Sb", 51), ("Te", 52), ("I", 53), ("Xe", 54)],
    [("Cs", 55), ("Ba", 56), ("La", 57), ("Hf", 72), ("Ta", 73), ("W", 74), ("Re", 75), ("Os", 76), ("Ir", 77), ("Pt", 78), ("Au", 79), ("Hg", 80), ("Tl", 81), ("Pb", 82), ("Bi", 83), ("Po", 84), ("At", 85), ("Rn", 86)],
    [("Fr", 87), ("Ra", 88), ("Ac", 89), ("Rf", 104), ("Db", 105), ("Sg", 106), ("Bh", 107), ("Hs", 108), ("Mt", 109), ("Ds", 110), ("Rg", 111), ("Cn", 112), ("Nh", 113), ("Fl", 114), ("Mc", 115), ("Lv", 116), ("Ts", 117), ("Og", 118)],
];

fn level_params(level: ThinkingLevel) -> (f32, f32, f32, &'static str, &'static str) {
    // (energy_norm, voltage, rot_speed, short_label, suffix)
    match level {
        ThinkingLevel::Low => (0.28, 0.40, 0.85, "Low", "Crystal"),
        ThinkingLevel::Medium => (0.54, 0.72, 1.55, "Medium", "Crystal"),
        ThinkingLevel::High => (0.80, 1.05, 2.45, "High", "Harmonic"),
        ThinkingLevel::Extra => (1.00, 1.40, 3.60, "Extra", "Overdrive"),
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Multi-band vertical gradient rect to give smooth anodized CNC aluminum depth without visible banding.
fn paint_vertical_gradient(
    painter: &egui::Painter,
    rect: Rect,
    rounding: f32,
    top: Color32,
    bottom: Color32,
    bands: usize,
) {
    painter.rect_filled(rect, Rounding::same(rounding), bottom);
    if bands <= 1 || rect.height() < 4.0 {
        return;
    }
    let bh = rect.height() / bands as f32;
    for i in 0..bands {
        let u = i as f32 / (bands - 1).max(1) as f32;
        let y0 = rect.top() + i as f32 * bh;
        let y1 = (y0 + bh + 0.7).min(rect.bottom());
        let r_band = Rect::from_min_max(Pos2::new(rect.left() + 0.4, y0), Pos2::new(rect.right() - 0.4, y1));
        let rnd = if i == 0 {
            Rounding { nw: rounding, ne: rounding, sw: 0.0, se: 0.0 }
        } else if i + 1 == bands {
            Rounding { nw: 0.0, ne: 0.0, sw: rounding, se: rounding }
        } else {
            Rounding::ZERO
        };
        painter.rect_filled(r_band, rnd, lerp_color(top, bottom, u));
    }
}

/// Small brushed-metal CNC module card (`MOD-01` / `MOD-02`).
fn draw_cnc_module_frame(painter: &egui::Painter, rect: Rect, accent: Color32, glow_left: bool) {
    // Very subtle diffused outer ambient rim bleed along outer console edge
    for (expand, alpha) in [(6.0, 5u8), (3.0, 10u8), (1.0, 18u8)] {
        let glow_rect = if glow_left {
            Rect::from_min_max(
                Pos2::new(rect.left() - expand, rect.top() + 12.0),
                Pos2::new(rect.left() + 4.0, rect.bottom() - 12.0),
            )
        } else {
            Rect::from_min_max(
                Pos2::new(rect.right() - 4.0, rect.top() + 12.0),
                Pos2::new(rect.right() + expand, rect.bottom() - 12.0),
            )
        };
        painter.rect_filled(glow_rect, Rounding::same(8.0), with_alpha(accent, alpha));
    }

    // Smooth dark charcoal anodized body (no bright teal header slab!)
    paint_vertical_gradient(
        painter,
        rect,
        12.0,
        Color32::from_rgb(44, 49, 58),
        Color32::from_rgb(24, 28, 34),
        22,
    );
    // Hairline dark chamfer bezel border
    painter.rect_stroke(rect, Rounding::same(12.0), Stroke::new(1.0_f32, Color32::from_rgb(66, 74, 86)));
    // Subtle outer emerald edge highlight on the exterior vertical rim only
    let rim_x = if glow_left { rect.left() + 0.8 } else { rect.right() - 0.8 };
    painter.line_segment(
        [Pos2::new(rim_x, rect.top() + 14.0), Pos2::new(rim_x, rect.bottom() - 14.0)],
        Stroke::new(1.0_f32, with_alpha(accent, 75)),
    );
    // Top specular machined aluminum hairline
    painter.line_segment(
        [Pos2::new(rect.left() + 12.0, rect.top() + 1.0), Pos2::new(rect.right() - 12.0, rect.top() + 1.0)],
        Stroke::new(0.9_f32, Color32::from_rgba_unmultiplied(150, 162, 180, 72)),
    );
}

/// Recessed `#050709` black data well inside `MOD-01` / `MOD-02`.
fn draw_recessed_well(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, Rounding::same(8.0), Color32::from_rgb(7, 8, 12));
    painter.rect_stroke(rect, Rounding::same(8.0), Stroke::new(1.0_f32, Color32::from_rgb(28, 34, 42)));
    // Subtle inner top shadow
    painter.line_segment(
        [Pos2::new(rect.left() + 8.0, rect.top() + 1.2), Pos2::new(rect.right() - 8.0, rect.top() + 1.2)],
        Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 165)),
    );
}

/// Draws a unique, literal visual icon for each element/material (reused in bottom chat pill too!).
pub fn draw_element_literal_icon(
    painter: &egui::Painter,
    rect: Rect,
    model_id: &str,
    color: Color32,
    level: ThinkingLevel,
    t: f32,
) {
    let energy = level_params(level).0;
    let speed = level_params(level).2;
    draw_element_orb_animated(painter, rect, model_id, color, energy, speed, t, false);
}

/// High-fidelity glowing glass-sphere + orbital atom centerpiece used on the OLED display and chat pill.
#[allow(clippy::too_many_arguments)]
fn draw_element_orb_animated(
    painter: &egui::Painter,
    rect: Rect,
    model_id: &str,
    color: Color32,
    energy: f32,
    speed: f32,
    t: f32,
    oled_hero: bool,
) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * (if oled_hero { 0.37 } else { 0.44 });
    let anim = t * speed;
    let pulse = 1.0 + (0.03 + 0.04 * energy) * (anim * 1.35).sin();

    // Ultra-smooth moody emerald-on-obsidian radial glow (low per-layer alpha so stack doesn't clip bright mint!)
    if oled_hero {
        for i in (1..=12).rev() {
            let frac = i as f32 / 12.0;
            let gr = r * (0.62 + frac * 1.40) * pulse;
            let a = ((1.0 - frac).powf(2.0) * (5.5 + 3.5 * energy)).clamp(1.0, 9.0) as u8;
            painter.circle_filled(c, gr, with_alpha(color, a));
        }
    } else {
        painter.circle_filled(c, r * 1.06 * pulse, with_alpha(color, (34.0 + 30.0 * energy) as u8));
    }

    // Back half / full glowing orbital rings tailored to each element
    let ring_count = if oled_hero { 3 } else { 2 };
    match model_id {
        "gemini-4-hydrogen" => {
            let a = anim * 0.55;
            let sep = r * 0.30;
            let h1 = Pos2::new(c.x - sep * a.cos(), c.y - sep * a.sin());
            let h2 = Pos2::new(c.x + sep * a.cos(), c.y + sep * a.sin());
            painter.line_segment([h1, h2], Stroke::new((r * 0.14).max(1.5), Color32::from_rgb(208, 244, 255)));
            painter.circle_filled(h1, r * 0.28, color);
            painter.circle_filled(h2, r * 0.28, Color32::from_rgb(174, 234, 255));
            painter.circle_filled(Pos2::new(h1.x - r * 0.08, h1.y - r * 0.08), r * 0.10, Color32::WHITE);
            draw_tilted_orbit(painter, c, r * 1.24, r * 0.44, -0.45 + anim * 0.08, anim * 1.2, color, oled_hero);
            draw_tilted_orbit(painter, c, r * 1.18, r * 0.40, 0.72 - anim * 0.06, -anim * 1.0, lerp_color(color, Color32::WHITE, 0.35), oled_hero);
        }
        "gemini-4-carbon" => {
            draw_glass_sphere(painter, c, r * 0.62 * pulse, color, oled_hero);
            let rot = anim * 0.32;
            let mut outer = Vec::with_capacity(6);
            let mut inner = Vec::with_capacity(6);
            for i in 0..6 {
                let ang = rot + i as f32 * (TAU / 6.0);
                outer.push(Pos2::new(c.x + r * 0.90 * ang.cos(), c.y + r * 0.90 * ang.sin()));
                inner.push(Pos2::new(c.x + r * 0.42 * (ang + PI / 6.0).cos(), c.y + r * 0.42 * (ang + PI / 6.0).sin()));
            }
            painter.add(egui::Shape::closed_line(outer.clone(), Stroke::new(if oled_hero { 1.7 } else { 1.3 }, lerp_color(color, Color32::WHITE, 0.45))));
            for i in 0..6 {
                painter.line_segment([outer[i], inner[i]], Stroke::new(1.0, with_alpha(Color32::WHITE, 165)));
                painter.circle_filled(outer[i], (r * 0.075).max(1.6), Color32::WHITE);
            }
            if oled_hero {
                draw_tilted_orbit(painter, c, r * 1.32, r * 0.44, 0.48, anim * 1.1, color, true);
            }
        }
        "gemini-4-neon" => {
            draw_glass_sphere(painter, c, r * 0.60 * pulse, color, oled_hero);
            let mut tube = Vec::with_capacity(32);
            for i in 0..=31 {
                let u = i as f32 / 31.0;
                let ang = u * TAU * 1.18 - PI * 0.5 + anim * 0.25;
                let rad = r * (0.58 + 0.34 * (u * PI).sin());
                tube.push(Pos2::new(c.x + rad * ang.cos(), c.y + rad * ang.sin()));
            }
            painter.add(egui::Shape::line(tube.clone(), Stroke::new((r * 0.22).max(2.6), with_alpha(color, 115))));
            painter.add(egui::Shape::line(tube, Stroke::new((r * 0.09).max(1.4), Color32::from_rgb(255, 228, 210))));
            draw_tilted_orbit(painter, c, r * 1.28, r * 0.46, -0.52, anim * 1.5, Color32::from_rgb(255, 160, 120), oled_hero);
        }
        "orchestrator-neon" | "orchestrator-carbon" => {
            draw_glass_sphere(painter, c, r * 0.48 * pulse, color, oled_hero);
            draw_tilted_orbit(painter, c, r * 1.22, r * 0.48, -0.45, anim * 1.2, color, oled_hero);
            draw_tilted_orbit(painter, c, r * 1.22, r * 0.48, 0.45, -anim * 1.2, Color32::from_rgb(46, 230, 166), oled_hero);
        }
        _ => {
            // Draw glass sphere FIRST so the crisp glowing orbital atom rings visibly wrap over it!
            draw_glass_sphere(painter, c, r * 0.62 * pulse, color, oled_hero);
            let tilts: &[f32] = if ring_count == 3 { &[-0.58, 0.52, 0.04] } else { &[-0.55, 0.55] };
            for (idx, &tilt) in tilts.iter().enumerate() {
                let dir = if idx % 2 == 0 { 1.0 } else { -1.15 };
                let phase = anim * (0.9 + idx as f32 * 0.35) * dir + idx as f32 * 2.1;
                let rx = r * (1.36 - idx as f32 * 0.08);
                let ry = r * (0.48 + (idx as f32 * 0.07) * (anim * 0.3).sin().abs());
                draw_tilted_orbit(
                    painter,
                    c,
                    rx,
                    ry,
                    tilt + if oled_hero { 0.08 * (anim * 0.25 + idx as f32).sin() } else { 0.0 },
                    phase,
                    color,
                    oled_hero,
                );
            }
        }
    }

    // Subtle expanding overdrive ripple at High/Extra
    if energy > 0.72 && oled_hero {
        let wave_u = (anim * 0.40).fract();
        let rr = r * (0.85 + 0.78 * wave_u);
        let alpha = ((1.0 - wave_u) * 58.0 * energy).clamp(0.0, 75.0) as u8;
        painter.circle_stroke(c, rr, Stroke::new(1.0_f32, with_alpha(lerp_color(color, Color32::WHITE, 0.35), alpha)));
    }
}

fn draw_glass_sphere(painter: &egui::Painter, c: Pos2, r: f32, color: Color32, hi_detail: bool) {
    painter.circle_filled(c, r, with_alpha(lerp_color(color, Color32::from_rgb(4, 18, 16), 0.65), 175));
    painter.circle_filled(Pos2::new(c.x - r * 0.14, c.y - r * 0.10), r * 0.76, with_alpha(color, 72));
    painter.circle_filled(Pos2::new(c.x + r * 0.12, c.y + r * 0.14), r * 0.56, with_alpha(lerp_color(color, Color32::WHITE, 0.35), 78));
    painter.circle_stroke(c, r, Stroke::new(if hi_detail { 1.3 } else { 1.0 }, with_alpha(lerp_color(color, Color32::WHITE, 0.52), 210)));
    let hl = Pos2::new(c.x - r * 0.32, c.y - r * 0.32);
    painter.circle_filled(hl, (r * 0.22).max(1.4), with_alpha(Color32::WHITE, 195));
    if hi_detail {
        painter.circle_filled(Pos2::new(c.x + r * 0.24, c.y + r * 0.28), (r * 0.09).max(1.2), with_alpha(Color32::WHITE, 125));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tilted_orbit(
    painter: &egui::Painter,
    c: Pos2,
    rx: f32,
    ry: f32,
    tilt: f32,
    electron_angle: f32,
    color: Color32,
    hi_detail: bool,
) {
    let (st, ct) = tilt.sin_cos();
    let segs = if hi_detail { 48usize } else { 22usize };
    let mut pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let a = i as f32 / segs as f32 * TAU;
        let lx = rx * a.cos();
        let ly = ry * a.sin();
        pts.push(Pos2::new(c.x + lx * ct - ly * st, c.y + lx * st + ly * ct));
    }
    if hi_detail {
        painter.add(egui::Shape::line(pts.clone(), Stroke::new(3.6, with_alpha(color, 46))));
    }
    painter.add(egui::Shape::line(pts, Stroke::new(if hi_detail { 1.45 } else { 1.1 }, lerp_color(color, Color32::WHITE, 0.42))));

    let lx = rx * electron_angle.cos();
    let ly = ry * electron_angle.sin();
    let ep = Pos2::new(c.x + lx * ct - ly * st, c.y + lx * st + ly * ct);
    painter.circle_filled(ep, if hi_detail { 4.8 } else { 2.6 }, with_alpha(color, 85));
    painter.circle_filled(ep, if hi_detail { 2.2 } else { 1.5 }, Color32::from_rgb(240, 255, 250));
}

/// Pentagon radar chart matching `ref_mod01.png` (`AA`, `Term`, `Cienc.`, `SWE`, `Vel.`).
fn draw_mod01_radar(painter: &egui::Painter, rect: Rect, values: [f32; 5], color: Color32) {
    let c = rect.center() + Vec2::new(-2.0, 2.0);
    let r = (rect.width().min(rect.height()) * 0.30).max(18.0);
    let labels = ["AA", "Term", "Cienc.", "SWE", "Vel."];

    for ring in [0.34_f32, 0.67, 1.0] {
        let mut pts = Vec::with_capacity(5);
        for i in 0..5 {
            let a = -PI * 0.5 + i as f32 * (TAU / 5.0);
            pts.push(Pos2::new(c.x + r * ring * a.cos(), c.y + r * ring * a.sin()));
        }
        painter.add(egui::Shape::closed_line(
            pts,
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(110, 124, 144, if ring == 1.0 { 90 } else { 48 })),
        ));
    }

    let mut data_pts = Vec::with_capacity(5);
    for (i, &val) in values.iter().enumerate() {
        let a = -PI * 0.5 + i as f32 * (TAU / 5.0);
        let tip = Pos2::new(c.x + r * a.cos(), c.y + r * a.sin());
        painter.line_segment([c, tip], Stroke::new(0.7_f32, Color32::from_rgba_unmultiplied(105, 118, 138, 48)));
        data_pts.push(Pos2::new(c.x + r * val.clamp(0.12, 1.0) * a.cos(), c.y + r * val.clamp(0.12, 1.0) * a.sin()));
        let lp = Pos2::new(c.x + (r + 12.5) * a.cos(), c.y + (r + 9.5) * a.sin());
        painter.text(lp, egui::Align2::CENTER_CENTER, labels[i], FontId::monospace(6.6), Color32::from_rgb(164, 174, 190));
    }

    painter.add(egui::Shape::convex_polygon(data_pts.clone(), with_alpha(color, 64), Stroke::new(1.4_f32, color)));
    for dp in data_pts {
        painter.circle_filled(dp, 1.9, lerp_color(color, Color32::WHITE, 0.45));
    }
}

/// Symmetric mirrored vertical-bar equalizer/waveform inside `MOD-02` bottom card.
fn draw_telemetry_waveform(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
    energy: f32,
    speed: f32,
    level: ThinkingLevel,
    t: f32,
    reduced_motion: bool,
) {
    let bars = 32usize;
    let pad_x = 18.0_f32;
    let usable_w = (rect.width() - pad_x * 2.0).max(40.0);
    let step = usable_w / (bars - 1) as f32;
    let cy = rect.center().y + 3.0;
    // Dramatic calm-to-overdrive amplitude envelope matching image.png on Low
    let max_half_h = (rect.height() * 0.22).max(6.0) * (0.36 + 0.88 * energy);
    let anim = if reduced_motion { 0.4 } else { t * speed };

    for i in 0..bars {
        let u = i as f32 / (bars - 1) as f32;
        let dist_center = ((u - 0.5) * 2.0).abs();
        let gauss = (-dist_center * dist_center * 4.4).exp();
        let wave = if reduced_motion {
            0.50 + 0.35 * (u * PI * 3.0).cos().abs()
        } else {
            let carrier = (u * (10.0 + energy * 18.0) - anim * 2.0).sin().abs();
            let harmonic = (u * (22.0 + energy * 24.0) + anim * 2.9).cos().abs();
            0.22 + 0.78 * (carrier * 0.65 + harmonic * 0.35)
        };
        let bh = (1.4 + wave * gauss * max_half_h * 2.0).min(rect.height() * 0.50);
        let x = rect.left() + pad_x + i as f32 * step;
        let alpha = (55.0 + gauss * 200.0).clamp(40.0, 255.0) as u8;
        let col = if dist_center < 0.20 {
            lerp_color(color, Color32::WHITE, 0.20 + 0.22 * energy)
        } else {
            color
        };
        if dist_center < 0.32 && bh > 4.0 {
            painter.line_segment(
                [Pos2::new(x, cy - bh * 0.54), Pos2::new(x, cy + bh * 0.54)],
                Stroke::new((step * 0.62).clamp(1.8, 3.4), with_alpha(color, alpha / 4)),
            );
        }
        painter.line_segment(
            [Pos2::new(x, cy - bh * 0.5), Pos2::new(x, cy + bh * 0.5)],
            Stroke::new((step * 0.34).clamp(1.3, 2.0), with_alpha(col, alpha)),
        );
    }

    if level == ThinkingLevel::Extra && !reduced_motion {
        let sweep_x = rect.left() + pad_x + ((t * 0.9).fract()) * usable_w;
        painter.circle_filled(Pos2::new(sweep_x, cy), 2.5, with_alpha(lerp_color(color, Color32::WHITE, 0.5), 145));
    }
}

/// Sculpted 3D anodized or translucent emissive mechanical keycap.
#[allow(clippy::too_many_arguments)]
fn draw_3d_keycap(
    painter: &egui::Painter,
    rect: Rect,
    atomic: u8,
    symbol: &str,
    accent_spec: Option<(&GeminiElementSpec, bool, bool)>, // (spec, is_selected, is_hovered)
    pressed: bool,
    t: f32,
    reduced_motion: bool,
) {
    let rnd = 3.5_f32;
    if let Some((sp, is_sel, is_hov)) = accent_spec {
        let is_aux_key = sp.is_aux;
        let lift = if pressed { 1.0 } else { -2.0 };
        let pulse = if reduced_motion {
            0.92
        } else {
            0.86 + 0.14 * (t * 2.6 + atomic as f32).sin()
        };
        let glow_alpha = if is_sel { (58.0 * pulse) as u8 } else if is_hov { 42 } else { 22 };
        painter.rect_filled(rect.expand(if is_sel { 3.5 } else { 2.0 }), Rounding::same(rnd + 2.0), with_alpha(sp.color, glow_alpha));
        let skirt = Rect::from_min_max(
            Pos2::new(rect.left() - 0.2, rect.top() + 3.0 + lift),
            Pos2::new(rect.right() + 0.2, rect.bottom() + 2.2),
        );
        painter.rect_filled(skirt, Rounding::same(rnd), if is_aux_key { Color32::from_rgb(20, 22, 28) } else { sp.color_side });
        let face = Rect::from_min_max(
            Pos2::new(rect.left() + 0.5, rect.top() + lift),
            Pos2::new(rect.right() - 0.5, rect.bottom() - 2.6 + lift * 0.4),
        );
        if is_aux_key {
            // Backlit dark smoked keycaps for AUX-06 (ORCH violet, Opus ice, Sonnet amber)
            let top_c = lerp_color(Color32::from_rgb(38, 42, 50), sp.color, if is_sel { 0.72 } else { 0.42 });
            let bot_c = lerp_color(Color32::from_rgb(18, 20, 26), sp.color_side, if is_sel { 0.75 } else { 0.45 });
            paint_vertical_gradient(painter, face, rnd, top_c, bot_c, 6);
            painter.rect_stroke(
                face,
                Rounding::same(rnd),
                Stroke::new(if is_sel { 1.2 } else { 0.9 }, if is_sel { Color32::WHITE } else { with_alpha(sp.color, 210) }),
            );
            // Bottom glowing under-rim accent line matching ref_center.png AUX-06
            painter.line_segment(
                [Pos2::new(face.left() + 3.0, face.bottom() - 0.8), Pos2::new(face.right() - 3.0, face.bottom() - 0.8)],
                Stroke::new(1.4, with_alpha(sp.color, 195)),
            );
        } else {
            let top_c = if is_sel { sp.color_hi } else { lerp_color(sp.color, sp.color_hi, 0.35) };
            let bot_c = if is_sel { sp.color } else { lerp_color(sp.color_side, sp.color, 0.65) };
            paint_vertical_gradient(painter, face, rnd, top_c, bot_c, 5);
            painter.rect_stroke(
                face,
                Rounding::same(rnd),
                Stroke::new(if is_sel { 1.25 } else { 0.85 }, if is_sel { Color32::WHITE } else { with_alpha(sp.color_hi, 195) }),
            );
        }
        painter.line_segment(
            [Pos2::new(face.left() + 3.0, face.top() + 1.0), Pos2::new(face.right() - 3.0, face.top() + 1.0)],
            Stroke::new(0.8, with_alpha(Color32::WHITE, 145)),
        );
        if atomic > 0 {
            painter.text(
                Pos2::new(face.left() + 2.8, face.top() + 2.0),
                egui::Align2::LEFT_TOP,
                atomic.to_string(),
                FontId::monospace(5.8),
                Color32::from_rgba_unmultiplied(12, 22, 26, 220),
            );
            painter.circle_filled(Pos2::new(face.right() - 4.0, face.top() + 4.0), 1.5, Color32::from_rgb(235, 255, 248));
        }
        let txt_col = if is_aux_key {
            Color32::from_rgb(240, 244, 250)
        } else if sp.symbol == "He" || sp.symbol == "H" || is_sel {
            Color32::from_rgb(12, 22, 26)
        } else {
            Color32::from_rgb(248, 252, 255)
        };
        let fsz = if symbol.len() > 3 { 7.6 } else if symbol.len() > 2 { 8.4 } else { 10.6 };
        painter.text(face.center() + Vec2::new(0.0, 2.0), egui::Align2::CENTER_CENTER, symbol, FontId::proportional(fsz), txt_col);
    } else {
        let skirt = Rect::from_min_max(Pos2::new(rect.left(), rect.top() + 3.0), Pos2::new(rect.right(), rect.bottom() + 0.5));
        painter.rect_filled(skirt, Rounding::same(rnd - 0.5), Color32::from_rgb(12, 15, 20));
        let face = Rect::from_min_max(Pos2::new(rect.left() + 0.6, rect.top()), Pos2::new(rect.right() - 0.6, rect.bottom() - 2.4));
        paint_vertical_gradient(painter, face, rnd - 0.5, Color32::from_rgb(54, 60, 72), Color32::from_rgb(26, 30, 38), 4);
        painter.rect_stroke(face, Rounding::same(rnd - 0.5), Stroke::new(0.75, Color32::from_rgb(20, 24, 30)));
        painter.line_segment(
            [Pos2::new(face.left() + 2.5, face.top() + 0.8), Pos2::new(face.right() - 2.5, face.top() + 0.8)],
            Stroke::new(0.6, Color32::from_rgba_unmultiplied(128, 142, 162, 60)),
        );
        if atomic > 0 {
            painter.text(
                Pos2::new(face.left() + 2.2, face.top() + 1.5),
                egui::Align2::LEFT_TOP,
                atomic.to_string(),
                FontId::monospace(5.2),
                Color32::from_rgb(112, 124, 142),
            );
        }
        painter.text(
            face.center() + Vec2::new(0.0, 2.0),
            egui::Align2::CENTER_CENTER,
            symbol,
            FontId::proportional(8.4),
            Color32::from_rgb(206, 214, 226),
        );
    }
}

fn draw_speaker_icon(painter: &egui::Painter, rect: Rect, color: Color32, muted: bool) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.34;
    let body = vec![
        Pos2::new(c.x - s * 0.9, c.y - s * 0.36),
        Pos2::new(c.x - s * 0.35, c.y - s * 0.36),
        Pos2::new(c.x + s * 0.2, c.y - s * 0.85),
        Pos2::new(c.x + s * 0.2, c.y + s * 0.85),
        Pos2::new(c.x - s * 0.35, c.y + s * 0.36),
        Pos2::new(c.x - s * 0.9, c.y + s * 0.36),
    ];
    painter.add(egui::Shape::convex_polygon(body, color, Stroke::NONE));
    if muted {
        painter.line_segment([Pos2::new(c.x + s * 0.45, c.y - s * 0.4), Pos2::new(c.x + s * 0.95, c.y + s * 0.4)], Stroke::new(1.3, color));
        painter.line_segment([Pos2::new(c.x + s * 0.95, c.y - s * 0.4), Pos2::new(c.x + s * 0.45, c.y + s * 0.4)], Stroke::new(1.3, color));
    } else {
        painter.line_segment([Pos2::new(c.x + s * 0.55, c.y - s * 0.36), Pos2::new(c.x + s * 0.72, c.y)], Stroke::new(1.2, color));
        painter.line_segment([Pos2::new(c.x + s * 0.72, c.y), Pos2::new(c.x + s * 0.55, c.y + s * 0.36)], Stroke::new(1.2, color));
        painter.line_segment([Pos2::new(c.x + s * 0.85, c.y - s * 0.62), Pos2::new(c.x + s * 1.08, c.y)], Stroke::new(1.1, with_alpha(color, 180)));
        painter.line_segment([Pos2::new(c.x + s * 1.08, c.y), Pos2::new(c.x + s * 0.85, c.y + s * 0.62)], Stroke::new(1.1, with_alpha(color, 180)));
    }
}

fn draw_diamond_glyph(painter: &egui::Painter, c: Pos2, r: f32, stroke: Color32, fill: Color32) {
    let pts = vec![
        Pos2::new(c.x, c.y - r),
        Pos2::new(c.x + r * 0.78, c.y),
        Pos2::new(c.x, c.y + r),
        Pos2::new(c.x - r * 0.78, c.y),
    ];
    painter.add(egui::Shape::convex_polygon(pts, fill, Stroke::new(1.0, stroke)));
}

pub fn render_gemini_periodic_menu(app: &mut OrbitApp, ctx: &egui::Context) {
    let reduced_motion = app.state.reduced_motion;
    let t = if reduced_motion { 0.0 } else { ctx.input(|i| i.time as f32) };
    let specs = gemini_element_specs();
    let active_spec = find_spec(&app.state.provider.model);
    let active_level = app.state.provider.thinking_level;
    let m = app.active_session().metrics.clone();

    let (target_energy, voltage, target_speed, _, suffix) = level_params(active_level);
    let anim_dur = if reduced_motion { 0.0 } else { 0.34 };
    let energy = if reduced_motion {
        target_energy
    } else {
        ctx.animate_value_with_time(egui::Id::new("prism_energy"), target_energy, anim_dur)
    };
    let speed = if reduced_motion {
        target_speed
    } else {
        ctx.animate_value_with_time(egui::Id::new("prism_speed"), target_speed, anim_dur)
    };
    let active_idx_anim = if reduced_motion {
        active_level.index() as f32
    } else {
        ctx.animate_value_with_time(egui::Id::new("prism_lvl_idx"), active_level.index() as f32, 0.24)
    };

    // Animated radar & benchmark bars so state transitions visibly morph at 60fps
    let mut anim_radar = [0.0_f32; 5];
    let lvl_boost = (active_level.index() as f32 - 0.0) * 0.095;
    for i in 0..5 {
        let base_v = active_spec.radar[i];
        let adj = if i == 4 {
            (base_v - active_level.index() as f32 * 0.06).clamp(0.20, 1.0)
        } else {
            (base_v + lvl_boost).clamp(0.18, 1.0)
        };
        anim_radar[i] = if reduced_motion {
            adj
        } else {
            ctx.animate_value_with_time(egui::Id::new(("prism_radar", i)), adj, anim_dur)
        };
    }

    let bench_vals = [
        (active_spec.bench_aa * (1.0 + active_level.index() as f32 * 0.08)).min(100.0),
        (active_spec.bench_term * (1.0 + active_level.index() as f32 * 0.11)).min(100.0),
        (active_spec.bench_hle * (1.0 + active_level.index() as f32 * 0.10)).min(100.0),
        (active_spec.bench_swe * (1.0 + active_level.index() as f32 * 0.045)).min(100.0),
        (active_spec.bench_tps * (1.0 - active_level.index() as f32 * 0.09)).max(18.0),
    ];
    let mut anim_bench = [0.0_f32; 5];
    for i in 0..5 {
        anim_bench[i] = if reduced_motion {
            bench_vals[i]
        } else {
            ctx.animate_value_with_time(egui::Id::new(("prism_bench", i)), bench_vals[i], anim_dur)
        };
    }

    // Track muted visual button inside egui temp memory so we don't bloat AppStateData
    let mute_id = egui::Id::new("prism_hw_muted");
    let mut hw_muted = ctx.data(|d| d.get_temp::<bool>(mute_id).unwrap_or(false));

    let mut close_menu = false;
    let mut picked_model: Option<(ProviderKind, &'static str, Option<ThinkingLevel>)> = None;
    let mut picked_level: Option<ThinkingLevel> = None;
    let mut trigger_refresh = false;
    let mut toggle_reduced_motion = false;
    let mut open_usage = false;

    let screen_w = ctx.screen_rect().width();
    let total_w = (screen_w - 28.0).clamp(840.0, 1320.0);
    let console_h = (total_w * 0.238).clamp(272.0, 314.0);

    let outer_frame = egui::Frame::none()
        .fill(Color32::from_rgba_unmultiplied(11, 14, 13, 248))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(46, 58, 54, 110)))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::symmetric(12.0, 10.0));

    egui::Window::new("gemini_periodic_selector")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .frame(outer_frame)
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -48.0))
        .show(ctx, |ui| {
            let avail_w = total_w - 24.0;
            ui.set_width(avail_w);
            ui.set_min_height(console_h);

            let grip_r = Rect::from_center_size(
                Pos2::new(ui.cursor().left() + avail_w * 0.5, ui.cursor().top() - 4.0),
                Vec2::new(30.0, 2.5),
            );
            ui.painter().rect_filled(grip_r, Rounding::same(1.5), Color32::from_rgb(88, 94, 100));

            let gap = 14.0_f32;
            let mod1_w = (avail_w * 0.222).clamp(246.0, 294.0);
            let mod2_w = (avail_w * 0.184).clamp(202.0, 248.0);
            let center_w = (avail_w - mod1_w - mod2_w - gap * 2.0).max(380.0);

            let (row_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, console_h), Sense::hover());
            let mod1_rect = Rect::from_min_size(row_rect.min, Vec2::new(mod1_w, console_h));
            let center_rect = Rect::from_min_size(Pos2::new(mod1_rect.right() + gap, row_rect.top()), Vec2::new(center_w, console_h));
            let mod2_rect = Rect::from_min_size(Pos2::new(center_rect.right() + gap, row_rect.top()), Vec2::new(mod2_w, console_h));

            let p = ui.painter();

            // ================================================================
            // 1. LEFT PANEL: MOD-01 // SPEC
            // ================================================================
            draw_cnc_module_frame(p, mod1_rect, active_spec.color, true);
            let m1_pad = 12.0_f32;
            let m1_l = mod1_rect.left() + m1_pad;
            let m1_r = mod1_rect.right() - m1_pad;
            let m1_inner_w = m1_r - m1_l;
            let mut y1 = mod1_rect.top() + 10.0;

            p.text(Pos2::new(m1_l, y1), egui::Align2::LEFT_TOP, "MOD-01 // SPEC", FontId::monospace(8.8), Color32::from_rgb(154, 166, 182));
            y1 += 18.0;

            // Colored badge pill + ACTIVO
            let badge_h = 18.0_f32;
            let badge_galley = p.layout_no_wrap(active_spec.badge.to_string(), FontId::monospace(8.0), active_spec.color_hi);
            let badge_rect = Rect::from_min_size(Pos2::new(m1_l, y1), Vec2::new(badge_galley.size().x + 20.0, badge_h));
            p.rect_filled(badge_rect, Rounding::same(4.5), with_alpha(active_spec.color_dim, 225));
            p.rect_stroke(badge_rect, Rounding::same(4.5), Stroke::new(0.9, active_spec.color));
            p.circle_filled(Pos2::new(badge_rect.left() + 8.0, badge_rect.center().y), 2.7, active_spec.color);
            p.galley(Pos2::new(badge_rect.left() + 15.0, badge_rect.center().y - badge_galley.size().y * 0.5), badge_galley, active_spec.color_hi);
            p.text(Pos2::new(m1_r, badge_rect.center().y), egui::Align2::RIGHT_CENTER, "ACTIVO", FontId::monospace(8.0), Color32::from_rgb(168, 178, 192));
            y1 += badge_h + 7.0;

            p.text(Pos2::new(m1_l, y1), egui::Align2::LEFT_TOP, active_spec.title, FontId::proportional(17.5), Color32::from_rgb(245, 248, 252));
            y1 += 24.0;

            let mut cx_tag = m1_l;
            for tag in active_spec.tags {
                let g = p.layout_no_wrap(tag.to_string(), FontId::proportional(8.6), Color32::from_rgb(210, 218, 228));
                let chip_r = Rect::from_min_size(Pos2::new(cx_tag, y1), Vec2::new(g.size().x + 11.0, 17.0));
                if chip_r.right() <= m1_r + 2.0 {
                    p.rect_filled(chip_r, Rounding::same(4.0), Color32::from_rgb(32, 37, 45));
                    p.rect_stroke(chip_r, Rounding::same(4.0), Stroke::new(0.8, Color32::from_rgb(68, 76, 88)));
                    p.galley(Pos2::new(chip_r.left() + 5.5, chip_r.center().y - g.size().y * 0.5), g, Color32::from_rgb(210, 218, 228));
                }
                cx_tag += chip_r.width() + 4.5;
            }
            y1 += 24.0;

            // Inner black well: Pentagon Radar + Benchmark Bars (generous spacing, zero overlap!)
            let footer_reserve = 56.0_f32;
            let well_rect = Rect::from_min_max(Pos2::new(m1_l, y1), Pos2::new(m1_r, mod1_rect.bottom() - footer_reserve));
            draw_recessed_well(p, well_rect);

            let radar_w = (well_rect.width() * 0.34).clamp(76.0, 96.0);
            let radar_rect = Rect::from_min_size(
                Pos2::new(well_rect.left() + 3.0, well_rect.top() + 18.0),
                Vec2::new(radar_w, (well_rect.height() - 28.0).max(74.0)),
            );
            draw_mod01_radar(p, radar_rect, anim_radar, active_spec.color);

            let bars_l = radar_rect.right() + 8.0;
            let bars_r = well_rect.right() - 8.0;
            let lbl_w = 40.0_f32;
            let val_w = 38.0_f32;
            let track_l = bars_l + lbl_w;
            let track_w = (bars_r - track_l - val_w).max(48.0);
            let row_defs = [
                ("AA v5", anim_bench[0] / 100.0, format!("{:.0}", anim_bench[0])),
                ("TermBench", anim_bench[1] / 100.0, format!("{:.1}%", anim_bench[1])),
                ("HLE-D", anim_bench[2] / 100.0, format!("{:.1}%", anim_bench[2])),
                ("SWE-Pro", anim_bench[3] / 100.0, format!("{:.1}%", anim_bench[3])),
                ("Velocidad", (anim_bench[4] / 360.0).clamp(0.05, 1.0), format!("{:.0} tok/s", anim_bench[4])),
            ];
            let block_h = (row_defs.len() as f32) * 16.5;
            let mut by = well_rect.center().y - block_h * 0.5 - 2.0;
            for (lbl, norm, val_txt) in row_defs {
                p.text(Pos2::new(bars_l, by + 6.0), egui::Align2::LEFT_CENTER, lbl, FontId::proportional(7.5), Color32::from_rgb(200, 210, 222));
                let tr = Rect::from_min_size(Pos2::new(track_l, by + 3.5), Vec2::new(track_w, 4.6));
                p.rect_filled(tr, Rounding::same(2.3), Color32::from_rgb(34, 40, 48));
                let fw = (tr.width() * norm.clamp(0.04, 1.0)).max(3.5);
                let fr = Rect::from_min_size(tr.min, Vec2::new(fw, tr.height()));
                p.rect_filled(fr.expand(1.1), Rounding::same(2.8), with_alpha(active_spec.color, 34));
                p.rect_filled(fr, Rounding::same(2.3), active_spec.color);
                for tk in [0.5_f32, 0.75] {
                    let tx = tr.left() + tr.width() * tk;
                    p.line_segment([Pos2::new(tx, tr.top()), Pos2::new(tx, tr.bottom())], Stroke::new(1.0, Color32::from_rgb(7, 8, 12)));
                }
                p.text(Pos2::new(bars_r, by + 6.0), egui::Align2::RIGHT_CENTER, val_txt, FontId::monospace(7.0), Color32::from_rgb(232, 238, 246));
                by += 16.5;
            }
            for (tk, lbl) in [(0.0_f32, "0"), (0.45, "50%"), (0.72, "75%"), (1.0, "100")] {
                let tx = track_l + track_w * tk;
                let al = if tk == 0.0 { egui::Align2::LEFT_TOP } else if tk == 1.0 { egui::Align2::RIGHT_TOP } else { egui::Align2::CENTER_TOP };
                p.text(Pos2::new(tx, by + 2.0), al, lbl, FontId::monospace(5.8), Color32::from_rgb(116, 128, 144));
            }

            // Segmented effort bar: Low | Medium | High | Extra (active has glowing underline!)
            let seg_rect = Rect::from_min_size(Pos2::new(m1_l, well_rect.bottom() + 8.0), Vec2::new(m1_inner_w, 26.0));
            p.rect_filled(seg_rect, Rounding::same(6.0), Color32::from_rgb(13, 16, 21));
            p.rect_stroke(seg_rect, Rounding::same(6.0), Stroke::new(0.9, Color32::from_rgb(52, 60, 72)));
            let seg_w = seg_rect.width() / 4.0;
            let hi_x = seg_rect.left() + active_idx_anim * seg_w + 1.5;
            let hi_r = Rect::from_min_size(Pos2::new(hi_x, seg_rect.top() + 1.5), Vec2::new(seg_w - 3.0, seg_rect.height() - 3.0));
            p.rect_filled(hi_r, Rounding::same(4.5), Color32::from_rgb(40, 46, 55));
            p.rect_stroke(hi_r, Rounding::same(4.5), Stroke::new(0.8, Color32::from_rgb(108, 118, 132)));
            let ul_r = Rect::from_min_size(Pos2::new(hi_r.left() + 8.0, hi_r.bottom() - 3.2), Vec2::new(hi_r.width() - 16.0, 2.2));
            p.rect_filled(ul_r.expand(2.0), Rounding::same(2.0), with_alpha(active_spec.color, 55));
            p.rect_filled(ul_r, Rounding::same(1.1), active_spec.color);

            for (idx, lvl) in [ThinkingLevel::Low, ThinkingLevel::Medium, ThinkingLevel::High, ThinkingLevel::Extra].iter().enumerate() {
                let br = Rect::from_min_size(Pos2::new(seg_rect.left() + idx as f32 * seg_w, seg_rect.top()), Vec2::new(seg_w, seg_rect.height()));
                let is_sel = active_level == *lvl;
                p.text(
                    br.center() + Vec2::new(0.0, -1.0),
                    egui::Align2::CENTER_CENTER,
                    lvl.label(),
                    FontId::proportional(9.6),
                    if is_sel { Color32::from_rgb(245, 249, 252) } else { Color32::from_rgb(172, 182, 194) },
                );
                if ui.interact(br, ui.id().with(("m1_lvl", idx)), Sense::click()).clicked() {
                    picked_level = Some(*lvl);
                }
            }

            let foot_y = mod1_rect.bottom() - 11.0;
            p.text(
                Pos2::new(m1_l, foot_y),
                egui::Align2::LEFT_CENTER,
                "Artificial Analysis v5.0 · Terminal-Bench · SWE-bench",
                FontId::monospace(6.4),
                Color32::from_rgb(126, 136, 150),
            );
            let info_c = Pos2::new(m1_r - 7.0, foot_y);
            let info_r = Rect::from_center_size(info_c, Vec2::splat(13.0));
            p.circle_stroke(info_c, 6.0, Stroke::new(0.8, Color32::from_rgb(98, 108, 122)));
            p.text(info_c, egui::Align2::CENTER_CENTER, "i", FontId::monospace(7.2), Color32::from_rgb(148, 160, 176));
            ui.interact(info_r, ui.id().with("prism_info"), Sense::hover())
                .on_hover_text("Benchmarks de referencia ilustrativos por nivel. La telemetría real de tu sesión aparece en MOD-02 y en el chat.");

            // ================================================================
            // 2. CENTER: PRISM-118 // CNC-6063 CHASSIS + ATTACHED AUX-06 PAD
            // ================================================================
            let aux_w = (center_w * 0.140).clamp(88.0, 112.0);
            let bridge_w = 8.0_f32;
            let kb_rect = Rect::from_min_size(
                Pos2::new(center_rect.left(), center_rect.top() + 8.0),
                Vec2::new(center_w - aux_w - bridge_w, console_h - 14.0),
            );
            let aux_h = kb_rect.height() * 0.54;
            let aux_rect = Rect::from_min_size(
                Pos2::new(kb_rect.right() + bridge_w, kb_rect.bottom() - aux_h + 2.0),
                Vec2::new(aux_w, aux_h),
            );

            let kb_skirt = Rect::from_min_max(kb_rect.min, Pos2::new(kb_rect.right(), kb_rect.bottom() + 4.0));
            p.rect_filled(kb_skirt, Rounding::same(16.0), Color32::from_rgb(15, 18, 23));
            p.rect_stroke(kb_skirt, Rounding::same(16.0), Stroke::new(1.2, Color32::from_rgb(88, 100, 116)));
            paint_vertical_gradient(
                p,
                kb_rect,
                15.0,
                Color32::from_rgb(52, 60, 72),
                Color32::from_rgb(22, 27, 35),
                20,
            );
            p.rect_stroke(kb_rect, Rounding::same(15.0), Stroke::new(1.2, Color32::from_rgb(94, 108, 126)));

            let plate = kb_rect.shrink2(Vec2::new(11.0, 11.0));
            let plate_shifted = Rect::from_min_max(plate.min, Pos2::new(plate.right(), plate.bottom() - 8.0));
            p.rect_filled(plate_shifted, Rounding::same(8.0), Color32::from_rgb(13, 16, 22));
            p.rect_stroke(plate_shifted, Rounding::same(8.0), Stroke::new(1.0, Color32::from_rgb(54, 64, 78)));
            p.rect_filled(plate_shifted.shrink(3.0), Rounding::same(5.0), Color32::from_rgb(38, 45, 56));

            p.text(
                Pos2::new(kb_rect.right() - 16.0, kb_rect.bottom() - 4.0),
                egui::Align2::RIGHT_BOTTOM,
                "PRISM-118 // CNC-6063",
                FontId::monospace(7.8),
                Color32::from_rgb(152, 164, 180),
            );

            let key_area = plate_shifted.shrink2(Vec2::new(5.0, 5.0));
            let kgap = 2.6_f32;
            let kw = (key_area.width() - kgap * 17.0) / 18.0;
            let kh = (key_area.height() - kgap * 6.0) / 7.0;
            let cell = |r: usize, c: usize| -> Rect {
                Rect::from_min_size(
                    Pos2::new(key_area.left() + c as f32 * (kw + kgap), key_area.top() + r as f32 * (kh + kgap)),
                    Vec2::new(kw, kh),
                )
            };

            let cryst_r = cell(0, 1);
            draw_3d_keycap(p, cryst_r, 0, "", None, false, t, reduced_motion);
            draw_diamond_glyph(p, cryst_r.center() + Vec2::new(0.0, -1.0), 4.6, Color32::from_rgb(172, 186, 206), Color32::from_rgb(112, 128, 148));

            // Integrated Recessed OLED Display — STRICTLY CLIPPED so glow never bleeds over keycaps!
            let oled_r = Rect::from_min_max(cell(0, 2).min, cell(1, 10).max).expand2(Vec2::new(-1.0, 1.0));
            p.rect_filled(oled_r.expand(1.5), Rounding::same(6.0), with_alpha(active_spec.color, 22));
            p.rect_filled(oled_r, Rounding::same(6.0), Color32::from_rgb(4, 8, 10));
            {
                let oled_p = p.with_clip_rect(oled_r.shrink(1.0));
                // Subtle moody radial emerald ambient wash (matches dark OLED glass in image.png)
                let orb_c = Pos2::new(oled_r.left() + oled_r.width() * 0.19, oled_r.center().y);
                for i in (1..=12).rev() {
                    let frac = i as f32 / 12.0;
                    let a = ((1.0 - frac).powf(2.0) * 5.2).clamp(1.0, 6.0) as u8;
                    oled_p.circle_filled(orb_c, oled_r.width() * (0.06 + frac * 0.42), with_alpha(active_spec.color, a));
                }
                // Faint watermark symbol nestled cleanly between orb and title
                oled_p.text(
                    Pos2::new(oled_r.left() + oled_r.width() * 0.30, oled_r.center().y + 2.0),
                    egui::Align2::LEFT_CENTER,
                    active_spec.symbol,
                    FontId::proportional(oled_r.height() * 0.54),
                    with_alpha(active_spec.color_hi, 14),
                );
                // Hero glowing orbiting glass orb strictly clipped inside OLED glass!
                let orb_r = Rect::from_center_size(orb_c, Vec2::splat(oled_r.height() * 0.84));
                draw_element_orb_animated(&oled_p, orb_r, active_spec.model_id, active_spec.color, energy, speed, t, true);

                // Right content inside OLED: eyebrow, capsule pill, bold title, effort pill rail
                let ol_x = oled_r.left() + oled_r.width() * 0.41;
                let ol_r = oled_r.right() - 10.0;
                let ol_top = oled_r.top() + 8.0;
                let pill_g = oled_p.layout_no_wrap(active_spec.oled_pill.to_string(), FontId::monospace(5.8), active_spec.color_hi);
                let op_r = Rect::from_min_size(Pos2::new(ol_r - pill_g.size().x - 9.0, ol_top - 1.5), Vec2::new(pill_g.size().x + 9.0, 11.5));
                oled_p.text(Pos2::new(ol_x, ol_top), egui::Align2::LEFT_TOP, active_spec.oled_eyebrow, FontId::monospace(6.1), with_alpha(active_spec.color_hi, 200));
                oled_p.rect_filled(op_r, Rounding::same(5.8), Color32::from_rgb(8, 16, 17));
                oled_p.rect_stroke(op_r, Rounding::same(5.8), Stroke::new(0.7, with_alpha(active_spec.color, 120)));
                oled_p.galley(Pos2::new(op_r.left() + 4.5, op_r.center().y - pill_g.size().y * 0.5), pill_g, active_spec.color_hi);

                oled_p.text(Pos2::new(ol_x, ol_top + 14.5), egui::Align2::LEFT_TOP, active_spec.title, FontId::proportional(19.0), Color32::from_rgb(245, 249, 252));

                let rail_w = (ol_r - ol_x).max(120.0);
                let rail_r = Rect::from_min_size(Pos2::new(ol_x, oled_r.bottom() - 24.0), Vec2::new(rail_w, 17.5));
                oled_p.rect_filled(rail_r, Rounding::same(8.8), Color32::from_rgb(9, 14, 16));
                oled_p.rect_stroke(rail_r, Rounding::same(8.8), Stroke::new(0.8, Color32::from_rgb(36, 50, 54)));
                let pw = rail_r.width() / 4.0;
                let p_hi = Rect::from_min_size(Pos2::new(rail_r.left() + active_idx_anim * pw + 1.0, rail_r.top() + 1.0), Vec2::new(pw - 2.0, rail_r.height() - 2.0));
                oled_p.rect_filled(p_hi.expand(1.5), Rounding::same(8.8), with_alpha(active_spec.color, 44));
                paint_vertical_gradient(&oled_p, p_hi, 7.8, active_spec.color_hi, active_spec.color_side, 5);
                oled_p.rect_stroke(p_hi, Rounding::same(7.8), Stroke::new(0.7, with_alpha(Color32::WHITE, 130)));

                for (idx, lvl) in [ThinkingLevel::Low, ThinkingLevel::Medium, ThinkingLevel::High, ThinkingLevel::Extra].iter().enumerate() {
                    let pr = Rect::from_min_size(Pos2::new(rail_r.left() + idx as f32 * pw, rail_r.top()), Vec2::new(pw, rail_r.height()));
                    let is_sel = active_level == *lvl;
                    oled_p.text(
                        pr.center(),
                        egui::Align2::CENTER_CENTER,
                        lvl.label(),
                        FontId::proportional(8.2),
                        if is_sel { Color32::from_rgb(10, 22, 20) } else { Color32::from_rgb(192, 206, 212) },
                    );
                    if ui.interact(pr, ui.id().with(("oled_lvl", idx)), Sense::click()).clicked() {
                        picked_level = Some(*lvl);
                    }
                }
            }
            p.rect_stroke(oled_r, Rounding::same(6.0), Stroke::new(1.1, Color32::from_rgb(76, 92, 102)));
            p.rect_stroke(oled_r.shrink(1.0), Rounding::same(5.0), Stroke::new(0.7, with_alpha(active_spec.color, 90)));

            // Top-right Control Bay (Row 0, Cols 11..=16)
            let slot_r = Rect::from_min_max(cell(0, 11).min, cell(0, 13).max).shrink2(Vec2::new(1.0, 2.0));
            p.rect_filled(slot_r, Rounding::same(4.0), Color32::from_rgb(38, 44, 56));
            p.rect_stroke(slot_r, Rounding::same(4.0), Stroke::new(0.9, Color32::from_rgb(120, 132, 148)));
            draw_diamond_glyph(p, Pos2::new(slot_r.left() + 10.0, slot_r.center().y), 3.6, Color32::from_rgb(180, 194, 212), Color32::from_rgb(130, 146, 168));
            // Tiny live level progress bar inside mini-slot
            let mb = Rect::from_min_size(Pos2::new(slot_r.left() + 20.0, slot_r.center().y - 1.5), Vec2::new((slot_r.width() - 28.0).max(10.0), 3.0));
            p.rect_filled(mb, Rounding::same(1.5), Color32::from_rgb(20, 26, 34));
            p.rect_filled(Rect::from_min_size(mb.min, Vec2::new(mb.width() * energy.clamp(0.18, 1.0), mb.height())), Rounding::same(1.5), active_spec.color);

            // Circular `+` refresh models button (Col 14)
            let plus_c = cell(0, 14).center();
            let plus_rad = kh.min(kw) * 0.42;
            p.circle_filled(plus_c, plus_rad, Color32::from_rgb(44, 52, 64));
            p.circle_stroke(plus_c, plus_rad, Stroke::new(1.1, Color32::from_rgb(142, 154, 170)));
            p.text(plus_c, egui::Align2::CENTER_CENTER, "+", FontId::proportional(13.0), Color32::from_rgb(236, 242, 248));
            if ui.interact(Rect::from_center_size(plus_c, Vec2::splat(plus_rad * 2.0)), ui.id().with("prism_plus"), Sense::click())
                .on_hover_text("Refrescar modelos desde tu API")
                .clicked()
            {
                trigger_refresh = true;
            }

            // Knurled rotary encoder knob (Col 15) — click cycles effort level!
            let knob_c = cell(0, 15).center();
            let knob_rad = kh.min(kw) * 0.48;
            p.circle_filled(knob_c + Vec2::new(0.0, 2.0), knob_rad + 1.0, Color32::from_rgb(10, 12, 16));
            p.circle_filled(knob_c, knob_rad, Color32::from_rgb(36, 44, 56));
            p.circle_stroke(knob_c, knob_rad, Stroke::new(1.6, Color32::from_rgb(148, 164, 182)));
            let knob_ang = -PI * 0.78 + active_idx_anim * 0.52;
            let tip = Pos2::new(knob_c.x + knob_rad * 0.76 * knob_ang.cos(), knob_c.y + knob_rad * 0.76 * knob_ang.sin());
            p.line_segment([knob_c, tip], Stroke::new(1.8, active_spec.color_hi));
            let knob_resp = ui.interact(Rect::from_center_size(knob_c, Vec2::splat(knob_rad * 2.1)), ui.id().with("prism_knob"), Sense::click())
                .on_hover_text("Rotar nivel de razonamiento (clic para avanzar)");
            if knob_resp.clicked() {
                picked_level = Some(ThinkingLevel::from_index((active_level.index() + 1) % 4));
            }

            // Square recessed `×` button (Col 16)
            let x_r = cell(0, 16).shrink2(Vec2::new(2.0, 2.0));
            p.rect_filled(x_r, Rounding::same(4.0), Color32::from_rgb(44, 52, 64));
            p.rect_stroke(x_r, Rounding::same(4.0), Stroke::new(1.0, Color32::from_rgb(132, 144, 160)));
            p.text(x_r.center(), egui::Align2::CENTER_CENTER, "×", FontId::proportional(13.0), Color32::from_rgb(232, 238, 246));
            if ui.interact(x_r, ui.id().with("prism_close_key"), Sense::click()).clicked() {
                close_menu = true;
            }

            // Render ALL 7×18 periodic table keycaps (skipping OLED & control bay regions)
            for (r_idx, row) in PERIODIC_GRID.iter().enumerate() {
                for (c_idx, &(sym, atomic)) in row.iter().enumerate() {
                    if sym.is_empty() {
                        continue;
                    }
                    let krect = cell(r_idx, c_idx);
                    if let Some(sp) = specs.iter().find(|s| !s.is_aux && s.symbol == sym) {
                        let is_sel = app.state.provider.model == sp.model_id;
                        let resp = ui.interact(krect.expand(1.5), ui.id().with(sp.model_id), Sense::click());
                        draw_3d_keycap(p, krect, atomic, sym, Some((sp, is_sel, resp.hovered())), resp.is_pointer_button_down_on(), t, reduced_motion);
                        if resp.on_hover_text(format!("{} · {}", sp.title, sp.badge)).clicked() {
                            let lvl = if is_sel { None } else { Some(sp.default_thinking) };
                            picked_model = Some((sp.provider, sp.model_id, lvl));
                        }
                    } else {
                        draw_3d_keycap(p, krect, atomic, sym, None, false, t, reduced_motion);
                    }
                }
            }

            // Metallic bridge connector between main chassis and AUX-06
            let br_r = Rect::from_min_max(
                Pos2::new(kb_rect.right() - 1.0, aux_rect.top() + 26.0),
                Pos2::new(aux_rect.left() + 1.0, aux_rect.bottom() - 22.0),
            );
            p.rect_filled(br_r, Rounding::same(2.0), Color32::from_rgb(138, 150, 166));
            p.rect_stroke(br_r, Rounding::same(2.0), Stroke::new(0.8, Color32::from_rgb(44, 52, 62)));

            // AUX-06 Mini Macro Pad
            let aux_skirt = Rect::from_min_max(aux_rect.min, Pos2::new(aux_rect.right(), aux_rect.bottom() + 4.0));
            p.rect_filled(aux_skirt, Rounding::same(11.0), Color32::from_rgb(16, 19, 24));
            p.rect_stroke(aux_skirt, Rounding::same(11.0), Stroke::new(1.1, Color32::from_rgb(92, 104, 120)));
            paint_vertical_gradient(p, aux_rect, 11.0, Color32::from_rgb(54, 62, 74), Color32::from_rgb(24, 28, 36), 8);
            p.rect_stroke(aux_rect, Rounding::same(11.0), Stroke::new(1.1, Color32::from_rgb(104, 116, 132)));
            p.text(Pos2::new(aux_rect.center().x, aux_rect.top() + 5.0), egui::Align2::CENTER_TOP, "AUX-06", FontId::monospace(7.6), Color32::from_rgb(176, 188, 204));

            let aux_inner = Rect::from_min_max(
                Pos2::new(aux_rect.left() + 8.0, aux_rect.top() + 17.0),
                Pos2::new(aux_rect.right() - 8.0, aux_rect.bottom() - 9.0),
            );
            p.rect_filled(aux_inner, Rounding::same(6.0), Color32::from_rgb(14, 17, 23));
            let agap = 3.5_f32;
            let akw = (aux_inner.width() - agap * 3.0) / 2.0;
            let akh = (aux_inner.height() - agap * 4.0) / 3.0;
            for sp in specs.iter().filter(|s| s.is_aux) {
                let ar = Rect::from_min_size(
                    Pos2::new(aux_inner.left() + agap + sp.col as f32 * (akw + agap), aux_inner.top() + agap + sp.row as f32 * (akh + agap)),
                    Vec2::new(akw, akh),
                );
                let is_sel = app.state.provider.model == sp.model_id;
                let resp = ui.interact(ar, ui.id().with(("aux", sp.model_id)), Sense::click());
                if sp.symbol == "◇" {
                    // Subtle dark sculpted diamond keycap (matches ref_center.png!)
                    draw_3d_keycap(p, ar, 0, "", None, resp.is_pointer_button_down_on(), t, reduced_motion);
                    draw_diamond_glyph(
                        p,
                        ar.center(),
                        3.4,
                        if is_sel || resp.hovered() { sp.color } else { Color32::from_rgb(156, 168, 184) },
                        if is_sel { sp.color } else { Color32::TRANSPARENT },
                    );
                } else {
                    draw_3d_keycap(p, ar, 0, sp.symbol, Some((sp, is_sel, resp.hovered())), resp.is_pointer_button_down_on(), t, reduced_motion);
                }
                if resp.on_hover_text(format!("{} · {}", sp.title, sp.badge)).clicked() {
                    let lvl = if is_sel { None } else { Some(sp.default_thinking) };
                    picked_model = Some((sp.provider, sp.model_id, lvl));
                }
            }

            // ================================================================
            // 3. RIGHT PANEL: MOD-02 // TELEMETRY
            // ================================================================
            draw_cnc_module_frame(p, mod2_rect, active_spec.color, false);
            let m2_pad = 12.0_f32;
            let m2_l = mod2_rect.left() + m2_pad;
            let m2_r = mod2_rect.right() - m2_pad;
            let mut y2 = mod2_rect.top() + 10.0;

            p.text(Pos2::new(m2_l, y2), egui::Align2::LEFT_TOP, "MOD-02 // TELEMETRY", FontId::monospace(9.0), Color32::from_rgb(162, 174, 190));
            y2 += 20.0;

            // 3 circular CNC hardware buttons: `F` | Speaker | `×`
            let btn_rad = 15.0_f32;
            let b_cy = y2 + btn_rad;
            let btn_xs = [m2_l + (m2_r - m2_l) * 0.18, (m2_l + m2_r) * 0.50, m2_r - (m2_r - m2_l) * 0.18];
            for (idx, bx) in btn_xs.iter().enumerate() {
                let bc = Pos2::new(*bx, b_cy);
                p.circle_filled(bc, btn_rad + 2.5, Color32::from_rgb(12, 15, 20));
                p.circle_stroke(bc, btn_rad + 2.0, Stroke::new(1.0, Color32::from_rgb(64, 72, 84)));
                let rim_col = if idx == 0 && !reduced_motion {
                    with_alpha(active_spec.color, 130)
                } else {
                    Color32::from_rgb(138, 150, 166)
                };
                p.circle_filled(bc, btn_rad, Color32::from_rgb(48, 55, 64));
                p.circle_stroke(bc, btn_rad, Stroke::new(1.1, rim_col));
                let hit = ui.interact(Rect::from_center_size(bc, Vec2::splat(btn_rad * 2.2)), ui.id().with(("m2_btn", idx)), Sense::click());
                match idx {
                    0 => {
                        p.text(bc, egui::Align2::CENTER_CENTER, "F", FontId::proportional(13.0), Color32::from_rgb(240, 244, 248));
                        if hit.on_hover_text(if reduced_motion { "Activar animaciones 60fps" } else { "Reducir animaciones" }).clicked() {
                            toggle_reduced_motion = true;
                        }
                    }
                    1 => {
                        draw_speaker_icon(p, Rect::from_center_size(bc, Vec2::splat(16.0)), Color32::from_rgb(220, 228, 238), hw_muted);
                        if hit.on_hover_text(if hw_muted { "Sonido silenciado" } else { "Sonido activo (visual)" }).clicked() {
                            hw_muted = !hw_muted;
                            ctx.data_mut(|d| d.insert_temp(mute_id, hw_muted));
                        }
                    }
                    _ => {
                        p.text(bc, egui::Align2::CENTER_CENTER, "×", FontId::proportional(13.0), Color32::from_rgb(226, 232, 240));
                        if hit.on_hover_text("Cerrar selector").clicked() {
                            close_menu = true;
                        }
                    }
                }
            }
            y2 += btn_rad * 2.0 + 14.0;

            // Context window well (`1M` or `512K`, `ÓPTIMO`, progress bar, ticks, `KV %`, `Libre`)
            let ctx_h = ((mod2_rect.bottom() - 12.0 - y2) * 0.62).clamp(112.0, 146.0);
            let ctx_well = Rect::from_min_size(Pos2::new(m2_l, y2), Vec2::new(m2_r - m2_l, ctx_h));
            draw_recessed_well(p, ctx_well);
            let cw_l = ctx_well.left() + 10.0;
            let cw_r = ctx_well.right() - 10.0;
            let win_toks = if m.context_window > 0 { m.context_window } else { 1_048_576 };
            let win_k = win_toks / 1024;
            let used_k = m.prompt_tokens / 1024;
            let free_k = win_k.saturating_sub(used_k);
            let win_title = if win_k >= 1000 { format!("{}M", win_k / 1024) } else { format!("{}K", win_k) };
            let used_pct = m.context_pct.clamp(0.0, 100.0);

            p.text(Pos2::new(cw_l, ctx_well.top() + 8.0), egui::Align2::LEFT_TOP, &win_title, FontId::proportional(19.0), Color32::from_rgb(245, 248, 252));
            let opt_lbl = if used_pct < 70.0 { "ÓPTIMO" } else if used_pct < 90.0 { "ALTO" } else { "CRÍTICO" };
            let opt_r = Rect::from_min_size(Pos2::new(cw_r - 48.0, ctx_well.top() + 10.0), Vec2::new(48.0, 16.0));
            p.rect_filled(opt_r, Rounding::same(3.5), Color32::from_rgb(18, 22, 28));
            p.rect_stroke(opt_r, Rounding::same(3.5), Stroke::new(0.8, Color32::from_rgb(66, 76, 88)));
            p.text(opt_r.center(), egui::Align2::CENTER_CENTER, opt_lbl, FontId::monospace(7.2), Color32::from_rgb(220, 228, 238));

            let mid_y = ctx_well.top() + ctx_h * 0.36;
            p.text(Pos2::new(cw_l, mid_y), egui::Align2::LEFT_CENTER, format!("{}K / {}K", used_k, win_k), FontId::monospace(8.2), Color32::from_rgb(232, 238, 246));
            p.text(Pos2::new(cw_r, mid_y), egui::Align2::RIGHT_CENTER, format!("{:.1}%", used_pct), FontId::monospace(8.0), Color32::from_rgb(176, 188, 202));

            let pb = Rect::from_min_size(Pos2::new(cw_l, mid_y + 16.0), Vec2::new(cw_r - cw_l, 5.2));
            p.rect_filled(pb, Rounding::same(2.6), Color32::from_rgb(38, 44, 52));
            let pfw = (pb.width() * (used_pct / 100.0).clamp(0.03, 1.0)).max(6.0);
            let pfr = Rect::from_min_size(pb.min, Vec2::new(pfw, pb.height()));
            p.rect_filled(pfr.expand(1.5), Rounding::same(3.5), with_alpha(active_spec.color, 55));
            p.rect_filled(pfr, Rounding::same(2.6), active_spec.color);

            let ticks_y = pb.bottom() + 10.0;
            for (f, lbl) in [
                (0.0_f32, "0".to_string()),
                (0.25, format!("{}K", win_k / 4)),
                (0.75, format!("{}K", win_k * 3 / 4)),
                (1.0, win_title.clone()),
            ] {
                let tx = pb.left() + pb.width() * f;
                let align = if f == 0.0 { egui::Align2::LEFT_TOP } else if f == 1.0 { egui::Align2::RIGHT_TOP } else { egui::Align2::CENTER_TOP };
                p.text(Pos2::new(tx, ticks_y), align, lbl, FontId::monospace(6.8), Color32::from_rgb(138, 150, 166));
            }

            let bot_y = ctx_well.bottom() - 12.0;
            p.text(Pos2::new(cw_l, bot_y), egui::Align2::LEFT_CENTER, format!("KV {:.0}%", m.cache_hit_pct), FontId::monospace(7.8), Color32::from_rgb(206, 214, 226));
            p.text(Pos2::new(cw_r, bot_y), egui::Align2::RIGHT_CENTER, format!("Libre {}K", free_k), FontId::monospace(7.8), Color32::from_rgb(206, 214, 226));
            if ui.interact(ctx_well, ui.id().with("prism_ctx_well"), Sense::click()).on_hover_text("Clic para abrir ventana detallada de uso").clicked() {
                open_usage = true;
            }

            // Bottom waveform telemetry well (`Low · 0.40V Emerald-Jade Crystal`)
            let wave_well = Rect::from_min_max(Pos2::new(m2_l, ctx_well.bottom() + 8.0), Pos2::new(m2_r, mod2_rect.bottom() - 11.0));
            draw_recessed_well(p, wave_well);
            let wave_lbl = format!("{} · {:.2}V {} {}", active_level.label(), voltage, active_spec.crystal_name, suffix);
            p.text(
                Pos2::new(wave_well.center().x, wave_well.top() + 8.0),
                egui::Align2::CENTER_TOP,
                wave_lbl,
                FontId::monospace(6.9),
                Color32::from_rgb(186, 198, 212),
            );
            draw_telemetry_waveform(p, wave_well, active_spec.color, energy, speed, active_level, t, reduced_motion);

            // Bottom 4 pagination dots (clickable!)
            let dot_y = wave_well.bottom() - 8.5;
            for idx in 0..4 {
                let dx = wave_well.center().x + (idx as f32 - 1.5) * 9.5;
                let is_sel = active_level.index() == idx;
                let dc = Pos2::new(dx, dot_y);
                p.circle_filled(dc, if is_sel { 2.6 } else { 1.9 }, if is_sel { active_spec.color } else { Color32::from_rgb(76, 86, 98) });
                if ui.interact(Rect::from_center_size(dc, Vec2::splat(10.0)), ui.id().with(("m2_dot", idx)), Sense::click()).clicked() {
                    picked_level = Some(ThinkingLevel::from_index(idx));
                }
            }

            // Optional extra models discovered directly from user's Gemini API key
            let known_ids: Vec<&str> = specs.iter().map(|s| s.model_id).collect();
            let extras: Vec<String> = app
                .fetched_models
                .iter()
                .filter(|id| !known_ids.contains(&id.as_str()))
                .cloned()
                .collect();
            if !extras.is_empty() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Otros en tu API:").size(9.5).color(Color32::from_rgb(154, 166, 184)));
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

    if let Some((prov, id, lvl_opt)) = picked_model {
        if app.state.provider.kind != prov {
            app.state.provider.kind = prov;
            app.state.provider.base_url = prov.default_base_url().to_string();
        }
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
    if toggle_reduced_motion {
        app.state.reduced_motion = !app.state.reduced_motion;
        app.persist();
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
                assert_eq!(PERIODIC_GRID[sp.row][sp.col].0, sp.symbol);
                assert_eq!(PERIODIC_GRID[sp.row][sp.col].1, sp.atomic_num);
            } else {
                assert!(sp.row < 3 && sp.col < 2, "invalid AUX-06 pos for {}", sp.title);
            }
        }
    }

    #[test]
    fn level_params_scale_monotonically() {
        let low = level_params(ThinkingLevel::Low);
        let med = level_params(ThinkingLevel::Medium);
        let high = level_params(ThinkingLevel::High);
        let extra = level_params(ThinkingLevel::Extra);
        assert!(low.0 < med.0 && med.0 < high.0 && high.0 < extra.0);
        assert!(low.1 < med.1 && med.1 < high.1 && high.1 < extra.1);
        assert!(low.2 < med.2 && med.2 < high.2 && high.2 < extra.2);
    }
}
