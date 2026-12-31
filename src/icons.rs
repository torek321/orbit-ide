use std::f32::consts::PI;

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

pub fn draw_gemini_sparkle(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.48;
    let inner = r * 0.27;
    let steps = 6;
    let mut pts = Vec::with_capacity(4 * steps);

    let arms = [
        (0.0_f32, PI * 0.5),
        (PI * 0.5, PI),
        (PI, PI * 1.5),
        (PI * 1.5, PI * 2.0),
    ];

    for (a0, a1) in arms {
        let tip = Pos2::new(c.x + r * a0.sin(), c.y - r * a0.cos());
        let next_tip = Pos2::new(c.x + r * a1.sin(), c.y - r * a1.cos());
        let mid_angle = (a0 + a1) * 0.5;
        let ctrl = Pos2::new(c.x + inner * mid_angle.sin(), c.y - inner * mid_angle.cos());

        for s in 0..steps {
            let t = s as f32 / steps as f32;
            let u = 1.0 - t;
            let p = Pos2::new(
                u * u * tip.x + 2.0 * u * t * ctrl.x + t * t * next_tip.x,
                u * u * tip.y + 2.0 * u * t * ctrl.y + t * t * next_tip.y,
            );
            pts.push(p);
        }
    }

    for i in 0..pts.len() {
        let p1 = pts[i];
        let p2 = pts[(i + 1) % pts.len()];
        painter.add(egui::Shape::convex_polygon(
            vec![c, p1, p2],
            color,
            Stroke::NONE,
        ));
    }
}

pub fn draw_claude_starburst(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.44;
    for i in 0..8 {
        let angle = (i as f32) * (PI / 4.0);
        let p = Pos2::new(c.x + r * angle.cos(), c.y + r * angle.sin());
        painter.line_segment([c, p], Stroke::new(1.5_f32, color));
    }
    painter.circle_filled(c, r * 0.22, color);
}

pub fn draw_model_ring(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.40;
    painter.circle_stroke(c, r, Stroke::new(1.5_f32, color));
    painter.circle_filled(c, r * 0.34, color);
}

pub fn draw_orbit_logo(painter: &egui::Painter, rect: Rect, _color: Color32) {
    draw_black_hole_icon(painter, rect, 0.0);
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| -> u8 { ((x as f32) + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        ch(a.r(), b.r()),
        ch(a.g(), b.g()),
        ch(a.b(), b.b()),
        ch(a.a(), b.a()),
    )
}

fn black_hole_palette(u: f32) -> Color32 {
    // Rich cosmic palette: gold -> orange -> magenta -> violet -> electric cyan -> gold
    let stops = [
        Color32::from_rgb(255, 224, 122), // incandescent gold
        Color32::from_rgb(255, 118, 42),  // solar orange
        Color32::from_rgb(232, 64, 198),  // plasma magenta
        Color32::from_rgb(122, 72, 245),  // deep violet
        Color32::from_rgb(44, 212, 245),  // electric cyan
        Color32::from_rgb(255, 224, 122), // wrap to gold
    ];
    let wrapped = u.rem_euclid(1.0) * (stops.len() - 1) as f32;
    let idx = wrapped.floor() as usize;
    let frac = wrapped - idx as f32;
    lerp_color(stops[idx], stops[(idx + 1).min(stops.len() - 1)], frac)
}

/// Renders a colorful, smoothly animated black hole (gravitational lensing arcs,
/// swirling accretion disk, photon ring, pure black event horizon, and orbiting sparks)
/// in 100% pure Rust vector drawing.
pub fn draw_black_hole_icon(painter: &egui::Painter, rect: Rect, time_secs: f32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.46;
    if r < 2.0 {
        return;
    }

    let tilt = -0.32_f32; // -18 deg accretion disk tilt
    let (sin_t, cos_t) = tilt.sin_cos();
    let spin = time_secs * 1.4;
    let pulse = 0.94 + 0.06 * (time_secs * 2.2).sin();

    // Helper: transform tilted elliptical coordinates to screen Pos2
    let ellipse_pt = |rx: f32, ry: f32, angle: f32| -> Pos2 {
        let lx = rx * angle.cos();
        let ly = ry * angle.sin();
        Pos2::new(c.x + lx * cos_t - ly * sin_t, c.y + lx * sin_t + ly * cos_t)
    };

    // 1. Soft breathing outer cosmic glow
    painter.circle_filled(
        c,
        r * 1.06 * pulse,
        Color32::from_rgba_unmultiplied(110, 56, 235, 34),
    );
    painter.circle_filled(
        c,
        r * 0.80 * pulse,
        Color32::from_rgba_unmultiplied(238, 92, 62, 36),
    );

    // 2. Gravitational lensing halo behind the event horizon (bent light arcs)
    let halo_segs = 28usize;
    let halo_r = r * 0.56;
    for i in 0..halo_segs {
        let a0 = (i as f32 / halo_segs as f32) * 2.0 * PI;
        let a1 = ((i + 1) as f32 / halo_segs as f32) * 2.0 * PI;
        let u = (i as f32 / halo_segs as f32) + time_secs * 0.22;
        let col = black_hole_palette(u);
        let alpha_col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 145);
        let p0 = Pos2::new(c.x + halo_r * a0.cos(), c.y + halo_r * a0.sin());
        let p1 = Pos2::new(c.x + halo_r * a1.cos(), c.y + halo_r * a1.sin());
        painter.line_segment([p0, p1], Stroke::new((r * 0.16).max(1.2), alpha_col));
    }

    // 3. Swirling accretion disk — BACK half (behind the black hole)
    let disk_rx = r * 0.98;
    let disk_ry = r * 0.30;
    let segs = 24usize;
    for i in 0..segs {
        let t0 = PI + (i as f32 / segs as f32) * PI;
        let t1 = PI + ((i + 1) as f32 / segs as f32) * PI;
        let u = (i as f32 / segs as f32) * 0.65 + spin * 0.22;
        let col = black_hole_palette(u);
        let p0 = ellipse_pt(disk_rx, disk_ry, t0);
        let p1 = ellipse_pt(disk_rx, disk_ry, t1);
        painter.line_segment(
            [p0, p1],
            Stroke::new(
                (r * 0.16).max(1.2),
                Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 195),
            ),
        );
    }

    // 4. Pure black event horizon core
    let eh_r = r * 0.44;
    painter.circle_filled(c, eh_r, Color32::from_rgb(4, 4, 9));

    // 5. Sharp glowing photon ring around the event horizon
    let ring_segs = 28usize;
    for i in 0..ring_segs {
        let a0 = (i as f32 / ring_segs as f32) * 2.0 * PI;
        let a1 = ((i + 1) as f32 / ring_segs as f32) * 2.0 * PI;
        let u = (i as f32 / ring_segs as f32) - time_secs * 0.35;
        let base = black_hole_palette(u);
        let bright = lerp_color(base, Color32::from_rgb(255, 248, 224), 0.35);
        let p0 = Pos2::new(c.x + eh_r * a0.cos(), c.y + eh_r * a0.sin());
        let p1 = Pos2::new(c.x + eh_r * a1.cos(), c.y + eh_r * a1.sin());
        painter.line_segment([p0, p1], Stroke::new((r * 0.08).max(1.0), bright));
    }

    // 6. Swirling accretion disk — FRONT half (sweeping dramatically across the core)
    for i in 0..segs {
        let frac = i as f32 / segs as f32;
        let t0 = frac * PI;
        let t1 = ((i + 1) as f32 / segs as f32) * PI;
        let u = frac * 0.85 + spin * 0.25 + 0.15;
        let col = black_hole_palette(u);
        let glow_w = (r * 0.21 * (0.65 + 0.35 * (frac * PI).sin())).max(1.4);
        let p0 = ellipse_pt(disk_rx, disk_ry, t0);
        let p1 = ellipse_pt(disk_rx, disk_ry, t1);
        painter.line_segment([p0, p1], Stroke::new(glow_w, col));

        // Hot white-gold inner Doppler highlight streak
        let core_col = lerp_color(col, Color32::from_rgb(255, 250, 235), 0.55);
        let ip0 = ellipse_pt(disk_rx * 0.82, disk_ry * 0.72, t0);
        let ip1 = ellipse_pt(disk_rx * 0.82, disk_ry * 0.72, t1);
        painter.line_segment([ip0, ip1], Stroke::new((glow_w * 0.42).max(0.8), core_col));
    }

    // 7. Orbiting plasma sparks / lensing particles
    for k in 0..4usize {
        let angle = spin * (0.9 + (k as f32) * 0.22) + (k as f32) * (PI * 0.5);
        let p = ellipse_pt(disk_rx * (0.92 + 0.08 * (k as f32 % 2.0)), disk_ry * 1.15, angle);
        let spark_col = black_hole_palette(angle / (2.0 * PI) + 0.1);
        let spark_r = (r * 0.075).max(1.1);
        painter.circle_filled(p, spark_r, lerp_color(spark_col, Color32::WHITE, 0.45));
    }
}

/// Procedurally generates a crisp colorful black hole RGBA icon in 100% pure Rust
/// for the OS window titlebar and taskbar.
pub fn generate_black_hole_icon_data(size: u32) -> eframe::egui::IconData {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let half = (size as f32) * 0.5;
    let tilt = -0.32_f32;
    let (sin_t, cos_t) = tilt.sin_cos();

    for y in 0..size {
        for x in 0..size {
            let nx = ((x as f32 + 0.5) - half) / half;
            let ny = ((y as f32 + 0.5) - half) / half;
            let dist = (nx * nx + ny * ny).sqrt();
            if dist > 1.0 {
                continue;
            }

            // Rotate into accretion disk plane
            let dx = nx * cos_t + ny * sin_t;
            let dy = -nx * sin_t + ny * cos_t;
            let ell_d = (dx * dx + (dy / 0.30).powi(2)).sqrt();
            let angle = dy.atan2(dx);
            let swirl_u = (angle / (2.0 * PI) + ell_d * 0.55).rem_euclid(1.0);

            let mut r = 0.0_f32;
            let mut g = 0.0_f32;
            let mut b = 0.0_f32;
            let mut a = 0.0_f32;

            // Deep cosmic ambient glow
            if dist < 0.98 {
                let glow = (1.0 - dist).powf(1.8) * 0.65;
                let gc = black_hole_palette((ny.atan2(nx) / (2.0 * PI) + 0.65).rem_euclid(1.0));
                r += (gc.r() as f32 / 255.0) * glow * 0.55;
                g += (gc.g() as f32 / 255.0) * glow * 0.45;
                b += (gc.b() as f32 / 255.0) * glow * 0.85;
                a = a.max(glow * 0.9);
            }

            // Gravitational lensing halo ring around event horizon
            let halo_band = (-((dist - 0.50) / 0.14).powi(2)).exp();
            if halo_band > 0.02 {
                let hc = black_hole_palette((ny.atan2(nx) / (2.0 * PI) + 0.15).rem_euclid(1.0));
                r += (hc.r() as f32 / 255.0) * halo_band * 0.85;
                g += (hc.g() as f32 / 255.0) * halo_band * 0.80;
                b += (hc.b() as f32 / 255.0) * halo_band * 0.95;
                a = a.max(halo_band * 0.95);
            }

            // Accretion disk band (back half sits behind the horizon)
            let disk_band = (-((ell_d - 0.78) / 0.24).powi(2)).exp();
            let in_front_disk = dy >= -0.02;
            let in_horizon = dist < 0.40;

            if disk_band > 0.02 && (!in_horizon || in_front_disk) {
                let dc = black_hole_palette(swirl_u);
                let boost = 0.85 + 0.45 * (1.0 - (ell_d - 0.78).abs().min(0.24) / 0.24);
                r = r * (1.0 - disk_band) + (dc.r() as f32 / 255.0) * boost * disk_band;
                g = g * (1.0 - disk_band) + (dc.g() as f32 / 255.0) * boost * disk_band;
                b = b * (1.0 - disk_band) + (dc.b() as f32 / 255.0) * boost * disk_band;
                a = a.max(disk_band.min(1.0));
            }

            // Pitch black event horizon core (obscures back disk, crossed by front disk)
            if in_horizon && !(disk_band > 0.30 && in_front_disk) {
                let edge_fade = ((0.40 - dist) / 0.05).clamp(0.0, 1.0);
                r *= 1.0 - edge_fade * 0.96;
                g *= 1.0 - edge_fade * 0.96;
                b *= 1.0 - edge_fade * 0.94;
                a = a.max(edge_fade);
            }

            // Crisp bright photon ring
            let photon = (-((dist - 0.40) / 0.045).powi(2)).exp();
            if photon > 0.05 {
                let pc = black_hole_palette((ny.atan2(nx) / (2.0 * PI) + 0.05).rem_euclid(1.0));
                r = (r + (pc.r() as f32 / 255.0 * 0.65 + 0.35) * photon).min(1.0);
                g = (g + (pc.g() as f32 / 255.0 * 0.65 + 0.35) * photon).min(1.0);
                b = (b + (pc.b() as f32 / 255.0 * 0.65 + 0.35) * photon).min(1.0);
                a = a.max(photon);
            }

            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }

    eframe::egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

pub fn draw_shield_icon(painter: &egui::Painter, rect: Rect, color: Color32, plus: bool) {
    let c = rect.center();
    let w = rect.width() * 0.36;
    let h = rect.height() * 0.42;
    let pts = vec![
        Pos2::new(c.x, c.y - h),
        Pos2::new(c.x + w, c.y - h * 0.62),
        Pos2::new(c.x + w * 0.85, c.y + h * 0.22),
        Pos2::new(c.x, c.y + h),
        Pos2::new(c.x - w * 0.85, c.y + h * 0.22),
        Pos2::new(c.x - w, c.y - h * 0.62),
    ];
    painter.add(egui::Shape::closed_line(pts, Stroke::new(1.4_f32, color)));

    if plus {
        let s = w * 0.42;
        painter.line_segment(
            [Pos2::new(c.x - s, c.y), Pos2::new(c.x + s, c.y)],
            Stroke::new(1.3_f32, color),
        );
        painter.line_segment(
            [Pos2::new(c.x, c.y - s), Pos2::new(c.x, c.y + s)],
            Stroke::new(1.3_f32, color),
        );
    } else {
        painter.line_segment(
            [
                Pos2::new(c.x - w * 0.38, c.y + h * 0.02),
                Pos2::new(c.x - w * 0.08, c.y + h * 0.32),
            ],
            Stroke::new(1.3_f32, color),
        );
        painter.line_segment(
            [
                Pos2::new(c.x - w * 0.08, c.y + h * 0.32),
                Pos2::new(c.x + w * 0.42, c.y - h * 0.24),
            ],
            Stroke::new(1.3_f32, color),
        );
    }
}

pub fn draw_bolt_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let w = rect.width() * 0.34;
    let h = rect.height() * 0.44;
    let top_tri = vec![
        Pos2::new(c.x + w * 0.25, c.y - h),
        Pos2::new(c.x - w * 0.85, c.y + h * 0.08),
        Pos2::new(c.x + w * 0.10, c.y + h * 0.08),
    ];
    let bot_tri = vec![
        Pos2::new(c.x - w * 0.10, c.y - h * 0.06),
        Pos2::new(c.x + w * 0.85, c.y - h * 0.06),
        Pos2::new(c.x - w * 0.25, c.y + h),
    ];
    painter.add(egui::Shape::convex_polygon(top_tri, color, Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(bot_tri, color, Stroke::NONE));
}

pub fn draw_check_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.34;
    painter.line_segment(
        [
            Pos2::new(c.x - r * 0.85, c.y + r * 0.05),
            Pos2::new(c.x - r * 0.15, c.y + r * 0.72),
        ],
        Stroke::new(1.7_f32, color),
    );
    painter.line_segment(
        [
            Pos2::new(c.x - r * 0.15, c.y + r * 0.72),
            Pos2::new(c.x + r * 0.95, c.y - r * 0.65),
        ],
        Stroke::new(1.7_f32, color),
    );
}

pub fn draw_context_ring(
    painter: &egui::Painter,
    rect: Rect,
    pct: f32,
    track_color: Color32,
    fill_color: Color32,
) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.38;
    painter.circle_stroke(c, r, Stroke::new(2.2_f32, track_color));

    let clamped = (pct / 100.0).clamp(0.0, 1.0);
    if clamped > 0.01 {
        let segs = ((clamped * 24.0).ceil() as usize).max(2);
        let start = -PI * 0.5;
        let span = clamped * PI * 2.0;
        let mut pts = Vec::with_capacity(segs + 1);
        for i in 0..=segs {
            let a = start + span * (i as f32 / segs as f32);
            pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
        }
        painter.add(egui::Shape::line(pts, Stroke::new(2.2_f32, fill_color)));
    }
}

pub fn draw_chevron_down(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let w = rect.width() * 0.28;
    let h = rect.height() * 0.18;
    painter.line_segment(
        [
            Pos2::new(c.x - w, c.y - h * 0.5),
            Pos2::new(c.x, c.y + h * 0.8),
        ],
        Stroke::new(1.4_f32, color),
    );
    painter.line_segment(
        [
            Pos2::new(c.x, c.y + h * 0.8),
            Pos2::new(c.x + w, c.y - h * 0.5),
        ],
        Stroke::new(1.4_f32, color),
    );
}

pub fn draw_plus_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.34;
    painter.line_segment(
        [Pos2::new(c.x - r, c.y), Pos2::new(c.x + r, c.y)],
        Stroke::new(1.6_f32, color),
    );
    painter.line_segment(
        [Pos2::new(c.x, c.y - r), Pos2::new(c.x, c.y + r)],
        Stroke::new(1.6_f32, color),
    );
}

pub fn draw_folder_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let w = rect.width() * 0.72;
    let h = rect.height() * 0.54;
    let c = rect.center();
    let x0 = c.x - w * 0.5;
    let y0 = c.y - h * 0.45;
    let pts = vec![
        Pos2::new(x0, y0),
        Pos2::new(x0 + w * 0.42, y0),
        Pos2::new(x0 + w * 0.54, y0 + h * 0.22),
        Pos2::new(x0 + w, y0 + h * 0.22),
        Pos2::new(x0 + w, y0 + h),
        Pos2::new(x0, y0 + h),
    ];
    painter.add(egui::Shape::closed_line(pts, Stroke::new(1.3_f32, color)));
}

pub fn draw_clock_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.38;
    painter.circle_stroke(c, r, Stroke::new(1.3_f32, color));
    painter.line_segment([c, Pos2::new(c.x, c.y - r * 0.55)], Stroke::new(1.3_f32, color));
    painter.line_segment(
        [c, Pos2::new(c.x + r * 0.42, c.y + r * 0.15)],
        Stroke::new(1.3_f32, color),
    );
}

pub fn draw_grid_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.18;
    let gap = s * 0.65;
    for dx in [-1.0_f32, 1.0_f32] {
        for dy in [-1.0_f32, 1.0_f32] {
            let box_rect = Rect::from_center_size(
                Pos2::new(c.x + dx * (s + gap * 0.5), c.y + dy * (s + gap * 0.5)),
                Vec2::splat(s * 1.5),
            );
            painter.rect_stroke(box_rect, 1.5, Stroke::new(1.2_f32, color));
        }
    }
}

pub fn draw_gear_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.28;
    painter.circle_stroke(c, r, Stroke::new(1.4_f32, color));
    for i in 0..6 {
        let a = i as f32 * (PI / 3.0);
        let p0 = Pos2::new(c.x + r * 1.05 * a.cos(), c.y + r * 1.05 * a.sin());
        let p1 = Pos2::new(c.x + r * 1.48 * a.cos(), c.y + r * 1.48 * a.sin());
        painter.line_segment([p0, p1], Stroke::new(1.4_f32, color));
    }
}

pub fn draw_search_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.28;
    let center = Pos2::new(c.x - r * 0.35, c.y - r * 0.35);
    painter.circle_stroke(center, r, Stroke::new(1.3_f32, color));
    painter.line_segment(
        [
            Pos2::new(center.x + r * 0.72, center.y + r * 0.72),
            Pos2::new(c.x + r * 1.15, c.y + r * 1.15),
        ],
        Stroke::new(1.4_f32, color),
    );
}

pub fn paint_icon_box(ui: &mut egui::Ui, size: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    rect
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_colorful_black_hole_icon_data() {
        let icon = generate_black_hole_icon_data(64);
        assert_eq!(icon.width, 64);
        assert_eq!(icon.height, 64);
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
        // Corner should be transparent
        assert_eq!(icon.rgba[3], 0);
        // Must contain vivid colorful pixels (not monochrome/empty)
        let colorful_pixels = icon
            .rgba
            .chunks_exact(4)
            .filter(|px| {
                let max = px[0].max(px[1]).max(px[2]);
                let min = px[0].min(px[1]).min(px[2]);
                px[3] > 180 && (max - min) > 60
            })
            .count();
        assert!(colorful_pixels > 200, "expected colorful accretion disk pixels, got {colorful_pixels}");
    }
}
