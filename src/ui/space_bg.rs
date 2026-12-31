use std::f32::consts::{PI, TAU};

use eframe::egui::{self, Color32, Pos2, Rect};

use crate::types::BackgroundKind;

/// Embedded HD 16:9 photorealistic default space backgrounds (`1440×810` JPEG).
/// Sources & public-domain NASA credits live in `assets/backgrounds/CREDITS.md`.
pub fn preset_jpeg_bytes(kind: BackgroundKind) -> Option<&'static [u8]> {
    match kind {
        BackgroundKind::AnimatedBlackHole => Some(include_bytes!("../../assets/backgrounds/black_hole.jpg")),
        BackgroundKind::AnimatedSaturn => Some(include_bytes!("../../assets/backgrounds/saturn.jpg")),
        BackgroundKind::AnimatedNebula => Some(include_bytes!("../../assets/backgrounds/nebula.jpg")),
        BackgroundKind::AnimatedSolarSystem => Some(include_bytes!("../../assets/backgrounds/solar_system.jpg")),
        BackgroundKind::AnimatedMeteorShower => Some(include_bytes!("../../assets/backgrounds/meteor_shower.jpg")),
        BackgroundKind::AnimatedAurora => Some(include_bytes!("../../assets/backgrounds/aurora.jpg")),
        BackgroundKind::AnimatedStarfield => Some(include_bytes!("../../assets/backgrounds/starfield.jpg")),
        BackgroundKind::None | BackgroundKind::AnimatedGradient | BackgroundKind::CustomImage => None,
    }
}

fn star_hash(mut n: u32) -> f32 {
    n = n.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((n >> ((n >> 28).wrapping_add(4))) ^ n).wrapping_mul(277_803_737);
    let out = (word >> 22) ^ word;
    (out as f32) / (u32::MAX as f32)
}

/// Delicate pinpoint twinkle overlay drawn subtly on top of real space photos when animations are enabled.
pub fn paint_ambient_twinkles(painter: &egui::Painter, rect: Rect, t: f32, count: u32, seed_offset: u32) {
    for i in 0..count {
        let base = i + seed_offset;
        let h1 = star_hash(base * 13 + 7);
        let h2 = star_hash(base * 29 + 19);
        let h3 = star_hash(base * 47 + 31);
        let h4 = star_hash(base * 67 + 53);

        // Gently breathe in place so the underlying photograph keeps crisp stars
        let wave = (t * (0.7 + h3 * 1.6) + h4 * TAU).sin().max(0.0);
        let twinkle = wave * wave * wave;
        if twinkle < 0.08 {
            continue;
        }
        let radius = if h4 > 0.88 { 1.35 } else { 0.85 };
        let alpha = (twinkle * (55.0 + 75.0 * h3)).clamp(0.0, 125.0) as u8;
        let col = if i % 7 == 0 {
            Color32::from_rgba_unmultiplied(186, 224, 255, alpha)
        } else if i % 11 == 0 {
            Color32::from_rgba_unmultiplied(255, 226, 186, alpha)
        } else {
            Color32::from_rgba_unmultiplied(245, 248, 255, alpha)
        };
        let pos = Pos2::new(rect.left() + h1 * rect.width(), rect.top() + h2 * rect.height());
        painter.circle_filled(pos, radius, col);
    }
}

/// Subtle periodic shooting stars streaking across the dark upper sky of the Perseids photo.
pub fn paint_shooting_stars(painter: &egui::Painter, rect: Rect, t: f32) {
    let white_uv = egui::pos2(0.0, 0.0);
    for m in 0..4u32 {
        let cycle = 4.6 + star_hash(m * 17 + 5) * 4.4;
        let offset = star_hash(m * 29 + 11) * cycle;
        let local_t = (t + offset) % cycle;
        let travel_dur = 0.85 + star_hash(m * 43 + 3) * 0.35;
        if local_t > travel_dur {
            continue;
        }
        let u = local_t / travel_dur;
        let fade = (u * PI).sin().clamp(0.0, 1.0);

        let sx = rect.left() + rect.width() * (0.24 + star_hash(m * 53 + 7) * 0.62);
        let sy = rect.top() + rect.height() * (0.04 + star_hash(m * 61 + 13) * 0.28);
        let dist = rect.width().max(rect.height()) * (0.24 + star_hash(m * 73) * 0.12);
        let dir = egui::vec2(-0.82, 0.57);
        let head = Pos2::new(sx, sy) + dir * (dist * u);
        let tail_len = (95.0 + star_hash(m * 89) * 75.0) * (0.65 + 0.35 * fade);
        let tail = head - dir * tail_len;
        let perp = egui::vec2(-dir.y, dir.x);

        let head_alpha = (210.0 * fade) as u8;
        let tint = if m % 2 == 0 { (222, 238, 255) } else { (255, 236, 206) };

        let mut mesh = egui::Mesh::default();
        let hw = 1.6_f32;
        mesh.vertices.push(egui::epaint::Vertex {
            pos: head + perp * hw,
            uv: white_uv,
            color: Color32::from_rgba_unmultiplied(tint.0, tint.1, tint.2, head_alpha),
        });
        mesh.vertices.push(egui::epaint::Vertex {
            pos: head - perp * hw,
            uv: white_uv,
            color: Color32::from_rgba_unmultiplied(tint.0, tint.1, tint.2, head_alpha),
        });
        mesh.vertices.push(egui::epaint::Vertex {
            pos: tail,
            uv: white_uv,
            color: Color32::from_rgba_unmultiplied(tint.0, tint.1, tint.2, 0),
        });
        mesh.indices.extend_from_slice(&[0, 1, 2]);
        painter.add(egui::Shape::mesh(mesh));

        painter.circle_filled(
            head,
            3.8,
            Color32::from_rgba_unmultiplied(tint.0, tint.1, tint.2, head_alpha / 3),
        );
        painter.circle_filled(
            head,
            1.6,
            Color32::from_rgba_unmultiplied(255, 255, 255, head_alpha),
        );
    }
}
