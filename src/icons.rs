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

pub fn draw_orbit_logo(painter: &egui::Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.40;
    painter.circle_stroke(c, r, Stroke::new(1.8_f32, color));
    painter.circle_filled(c, r * 0.35, color);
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
