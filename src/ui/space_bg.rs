use std::f32::consts::{PI, TAU};

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

use crate::ui::background::{paint_aurora_ribbon, paint_soft_glow_orb};

fn star_hash(mut n: u32) -> f32 {
    n = n.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((n >> ((n >> 28).wrapping_add(4))) ^ n).wrapping_mul(277_803_737);
    let out = (word >> 22) ^ word;
    (out as f32) / (u32::MAX as f32)
}

fn paint_stars(painter: &egui::Painter, rect: Rect, t: f32, count: u32, drift: f32, seed_offset: u32) {
    for i in 0..count {
        let base = i + seed_offset;
        let h1 = star_hash(base * 13 + 7);
        let h2 = star_hash(base * 29 + 19);
        let h3 = star_hash(base * 47 + 31);
        let h4 = star_hash(base * 67 + 53);

        let x_norm = ((h1 + t * drift * (0.3 + h3 * 0.7)).rem_euclid(1.0)).clamp(0.0, 1.0);
        let y_norm = ((h2 + (t * 0.04 * h4).sin() * 0.004).rem_euclid(1.0)).clamp(0.0, 1.0);
        let twinkle = 0.42 + 0.58 * (t * (0.9 + h3 * 2.1) + h4 * TAU).sin().abs();
        let radius = if h4 > 0.92 {
            1.9
        } else if h4 > 0.65 {
            1.3
        } else {
            0.85
        };
        let alpha = (twinkle * (95.0 + 130.0 * h3)).clamp(25.0, 235.0) as u8;
        let col = if i % 11 == 0 {
            Color32::from_rgba_unmultiplied(150, 218, 255, alpha)
        } else if i % 17 == 0 {
            Color32::from_rgba_unmultiplied(255, 224, 178, alpha)
        } else if i % 23 == 0 {
            Color32::from_rgba_unmultiplied(206, 176, 255, alpha)
        } else {
            Color32::from_rgba_unmultiplied(238, 242, 255, alpha)
        };
        let pos = Pos2::new(rect.left() + x_norm * rect.width(), rect.top() + y_norm * rect.height());
        painter.circle_filled(pos, radius, col);
        if h4 > 0.965 {
            let fl = radius * 4.2 * twinkle;
            let fc = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha / 2);
            painter.line_segment([Pos2::new(pos.x - fl, pos.y), Pos2::new(pos.x + fl, pos.y)], Stroke::new(0.8, fc));
            painter.line_segment([Pos2::new(pos.x, pos.y - fl), Pos2::new(pos.x, pos.y + fl)], Stroke::new(0.8, fc));
        }
    }
}

/// Draws a smooth elliptical translucent band (`start_angle..=end_angle`) with feathered inner/outer edges.
#[allow(clippy::too_many_arguments)]
fn paint_ring_arc_mesh(
    painter: &egui::Painter,
    center: Pos2,
    rx_in: f32,
    ry_in: f32,
    rx_out: f32,
    ry_out: f32,
    tilt: f32,
    start_a: f32,
    end_a: f32,
    segs: usize,
    rgb: (u8, u8, u8),
    peak_alpha: u8,
) {
    let (st, ct) = tilt.sin_cos();
    let white_uv = egui::pos2(0.0, 0.0);
    let edge = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, 0);
    let mid = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, peak_alpha);
    let mut mesh = egui::Mesh::default();

    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let a = start_a + u * (end_a - start_a);
        let (sa, ca) = a.sin_cos();
        let rx_m = 0.5 * (rx_in + rx_out);
        let ry_m = 0.5 * (ry_in + ry_out);

        for (rx, ry, col) in [(rx_in, ry_in, edge), (rx_m, ry_m, mid), (rx_out, ry_out, edge)] {
            let lx = rx * ca;
            let ly = ry * sa;
            let pos = Pos2::new(center.x + lx * ct - ly * st, center.y + lx * st + ly * ct);
            mesh.vertices.push(egui::epaint::Vertex { pos, uv: white_uv, color: col });
        }
        if i > 0 {
            let b = (i * 3) as u32;
            let p = b - 3;
            mesh.indices.extend_from_slice(&[p, b, p + 1, p + 1, b, b + 1]);
            mesh.indices.extend_from_slice(&[p + 1, b + 1, p + 2, p + 2, b + 1, b + 2]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// 1. Supermassive Gargantua-style Black Hole with gravitational lensing arches and glowing accretion disk.
pub fn paint_black_hole(painter: &egui::Painter, rect: Rect, t: f32) {
    painter.rect_filled(rect, 0.0, Color32::from_rgb(5, 6, 12));
    paint_stars(painter, rect, t, 140, 0.002, 100);

    let c = Pos2::new(rect.left() + rect.width() * 0.56, rect.top() + rect.height() * 0.49);
    let r = rect.width().min(rect.height()) * 0.145;
    let pulse = 1.0 + 0.03 * (t * 0.9).sin();
    let tilt = -0.22_f32;

    // Wide deep-space amber/violet gravitational glow
    paint_soft_glow_orb(painter, c, r * 4.4, (132, 64, 196), 8.0);
    paint_soft_glow_orb(painter, c, r * 3.1 * pulse, (242, 134, 48), 16.0);
    paint_soft_glow_orb(painter, Pos2::new(c.x - r * 1.1, c.y), r * 2.2, (255, 198, 92), 12.0);

    // Back half of tilted accretion disk (behind shadow)
    paint_ring_arc_mesh(painter, c, r * 1.20, r * 0.30, r * 3.60, r * 0.78, tilt, PI, TAU, 48, (186, 78, 168), 64);
    paint_ring_arc_mesh(painter, c, r * 1.10, r * 0.25, r * 2.95, r * 0.58, tilt, PI, TAU, 48, (248, 146, 52), 130);
    paint_ring_arc_mesh(painter, c, r * 1.04, r * 0.22, r * 2.15, r * 0.38, tilt, PI, TAU, 48, (255, 224, 152), 185);

    // Gravitational lensing upper & lower vertical halo arches wrapping over the event horizon
    paint_ring_arc_mesh(painter, c, r * 0.96, r * 0.92, r * 1.62, r * 1.50, tilt, PI, TAU, 48, (242, 136, 54), 120);
    paint_ring_arc_mesh(painter, c, r * 0.98, r * 0.96, r * 1.32, r * 1.24, tilt, PI, TAU, 48, (255, 228, 164), 170);
    paint_ring_arc_mesh(painter, c, r * 0.96, r * 0.90, r * 1.48, r * 1.38, tilt, 0.0, PI, 48, (226, 112, 62), 92);

    // Pitch-black event horizon shadow
    painter.circle_filled(c, r, Color32::from_rgb(2, 2, 5));
    // Razor-thin glowing photon ring
    painter.circle_stroke(c, r + 0.8, Stroke::new(1.8, Color32::from_rgba_unmultiplied(255, 222, 158, 220)));

    // Front half of tilted accretion disk (sweeps in front of black hole!)
    paint_ring_arc_mesh(painter, c, r * 1.20, r * 0.30, r * 3.85, r * 0.82, tilt, 0.0, PI, 48, (176, 68, 158), 72);
    paint_ring_arc_mesh(painter, c, r * 1.08, r * 0.24, r * 3.10, r * 0.60, tilt, 0.0, PI, 48, (250, 142, 48), 160);
    paint_ring_arc_mesh(painter, c, r * 1.02, r * 0.20, r * 2.25, r * 0.38, tilt, 0.0, PI, 48, (255, 232, 168), 215);

    // Orbiting bright plasma knots along front/back disk for subtle live motion
    let (st, ct) = tilt.sin_cos();
    for i in 0..18u32 {
        let ang = t * (0.28 + star_hash(i * 11) * 0.25) + star_hash(i * 19) * TAU;
        let rad = r * (1.28 + star_hash(i * 31) * 1.95);
        let lx = rad * ang.cos();
        let ly = rad * 0.22 * ang.sin();
        let pos = Pos2::new(c.x + lx * ct - ly * st, c.y + lx * st + ly * ct);
        let doppler = 0.55 + 0.45 * (-ang.cos()).max(0.0);
        let a = (doppler * 190.0) as u8;
        painter.circle_filled(pos, 1.5 + star_hash(i * 41) * 1.8, Color32::from_rgba_unmultiplied(255, 218, 148, a));
    }
}

/// 2. Ringed gas giant Saturn with Cassini division, atmospheric bands, terminator shadow, and orbiting moon.
pub fn paint_saturn(painter: &egui::Painter, rect: Rect, t: f32) {
    painter.rect_filled(rect, 0.0, Color32::from_rgb(6, 9, 18));
    paint_soft_glow_orb(painter, Pos2::new(rect.left() + rect.width() * 0.22, rect.top() + rect.height() * 0.25), rect.width() * 0.45, (42, 92, 184), 10.0);
    paint_soft_glow_orb(painter, Pos2::new(rect.left() + rect.width() * 0.68, rect.top() + rect.height() * 0.52), rect.width() * 0.36, (212, 168, 108), 10.0);
    paint_stars(painter, rect, t, 150, 0.0012, 200);

    let c = Pos2::new(rect.left() + rect.width() * 0.63, rect.top() + rect.height() * 0.47);
    let r = rect.width().min(rect.height()) * 0.19;
    let tilt = -0.32_f32;

    // Back half of Saturn's multi-band icy rings
    paint_ring_arc_mesh(painter, c, r * 1.32, r * 0.30, r * 1.58, r * 0.36, tilt, PI, TAU, 52, (158, 144, 128), 80);
    paint_ring_arc_mesh(painter, c, r * 1.60, r * 0.37, r * 2.12, r * 0.49, tilt, PI, TAU, 52, (226, 204, 166), 145);
    // Cassini gap left dark between 2.12 and 2.26
    paint_ring_arc_mesh(painter, c, r * 2.26, r * 0.52, r * 2.66, r * 0.61, tilt, PI, TAU, 52, (186, 178, 164), 115);

    // Subtle atmospheric rim halo
    paint_soft_glow_orb(painter, c, r * 1.48, (228, 194, 140), 12.0);

    // Shaded Saturn planet sphere using a tilted 3D hemisphere mesh so cloud bands
    // curve smoothly to the silhouette and align exactly with the ring plane.
    let (st, ct) = tilt.sin_cos();
    let white_uv = egui::pos2(0.0, 0.0);
    let sun_len = (0.62_f32 * 0.62 + 0.48 * 0.48 + 0.62 * 0.62).sqrt();
    let (sx_l, sy_l, sz_l) = (-0.62 / sun_len, -0.48 / sun_len, 0.62 / sun_len);
    let lat_steps = 30usize;
    let lon_steps = 36usize;
    let mut sphere = egui::Mesh::default();
    let drift = t * 0.22;

    let lerp = |a: f32, b: f32, w: f32| a + (b - a) * w;
    let mix_rgb = |c0: (f32, f32, f32), c1: (f32, f32, f32), w: f32| {
        let w = w.clamp(0.0, 1.0);
        (lerp(c0.0, c1.0, w), lerp(c0.1, c1.1, w), lerp(c0.2, c1.2, w))
    };

    for j in 0..=lat_steps {
        let theta = -PI * 0.5 + PI * (j as f32 / lat_steps as f32);
        let ly = theta.sin();
        let ring_r = theta.cos();
        for i in 0..=lon_steps {
            let phi = -PI * 0.5 + PI * (i as f32 / lon_steps as f32);
            let lx = ring_r * phi.sin();
            let lz = ring_r * phi.cos();

            // Rotate into tilted screen space; keep slight oblateness (Saturn is slightly squashed at poles)
            let ly_ob = ly * 0.94;
            let nx = lx * ct - ly * st;
            let ny = lx * st + ly * ct;
            let nz = lz;
            let pos = Pos2::new(
                c.x + r * (lx * ct - ly_ob * st),
                c.y + r * (lx * st + ly_ob * ct),
            );

            // Smooth atmospheric latitude bands with gentle live zonal drift
            let lat_w = ly
                + 0.014 * (phi * 2.5 + drift + ly * 8.0).sin()
                + 0.006 * (phi * 5.0 - drift * 1.3 + ly * 15.0).cos();
            let base = (204.0_f32, 174.0_f32, 132.0_f32);
            let cream = (238.0, 218.0, 178.0);
            let ochre = (162.0, 126.0, 86.0);
            let slate = (108.0, 102.0, 104.0);
            let band_wave = 0.5 + 0.5 * (lat_w * 13.5).sin();
            let fine_wave = 0.5 + 0.5 * (lat_w * 27.0 + 0.8).cos();
            let mut col = mix_rgb(ochre, cream, band_wave * 0.68 + fine_wave * 0.32);
            col = mix_rgb(col, base, 0.24);
            // Bright equatorial zone
            let eq = (-((lat_w + 0.08) / 0.16).powi(2)).exp();
            col = mix_rgb(col, (244.0, 226.0, 188.0), eq * 0.58);
            // Darker mid-latitude temperate belts
            let b1 = (-((lat_w - 0.28) / 0.11).powi(2)).exp();
            let b2 = (-((lat_w + 0.40) / 0.10).powi(2)).exp();
            col = mix_rgb(col, (138.0, 108.0, 76.0), (b1 * 0.52 + b2 * 0.44).min(0.65));
            // Subtle cool dusty polar hoods
            let pole = ((lat_w.abs() - 0.68) / 0.32).clamp(0.0, 1.0);
            col = mix_rgb(col, slate, pole * pole * 0.72);

            // Directional sunlight from upper-left + soft ambient fill + limb darkening
            let diff = (nx * sx_l + ny * sy_l + nz * sz_l).max(0.0);
            let lit = 0.10 + 0.94 * diff.powf(0.84);
            let limb = 0.72 + 0.28 * nz.max(0.0).powf(0.45);
            // Delicate shadow cast by the rings onto the sunlit equatorial band
            let shadow_band = (-((ly - 0.14) / 0.08).powi(2)).exp();
            let ring_shadow = 1.0 - 0.28 * shadow_band * (0.3 + 0.7 * (lx + 0.35).clamp(0.0, 1.0));
            let shade = (lit * limb * ring_shadow).clamp(0.04, 1.12);

            let cr = (col.0 * shade).clamp(0.0, 255.0) as u8;
            let cg = (col.1 * shade).clamp(0.0, 255.0) as u8;
            let cb = (col.2 * shade).clamp(0.0, 255.0) as u8;
            sphere.vertices.push(egui::epaint::Vertex {
                pos,
                uv: white_uv,
                color: Color32::from_rgb(cr, cg, cb),
            });
        }
    }
    let stride = (lon_steps + 1) as u32;
    for j in 0..lat_steps as u32 {
        for i in 0..lon_steps as u32 {
            let a = j * stride + i;
            let b = a + 1;
            let d = (j + 1) * stride + i;
            let e = d + 1;
            sphere.indices.extend_from_slice(&[a, b, d, b, e, d]);
        }
    }
    painter.add(egui::Shape::mesh(sphere));

    // Faint sunlit upper-left atmospheric limb arc, smoothly tapered at both ends
    let mut limb_mesh = egui::Mesh::default();
    let limb_segs = 32usize;
    let a0 = PI * 0.88;
    let a1 = PI * 1.66;
    for i in 0..=limb_segs {
        let u = i as f32 / limb_segs as f32;
        let a = a0 + u * (a1 - a0);
        let (sa, ca) = a.sin_cos();
        let fade = (u * PI).sin().powf(1.2);
        let mid_col = Color32::from_rgba_unmultiplied(250, 232, 194, (64.0 * fade) as u8);
        let zero_col = Color32::from_rgba_unmultiplied(250, 232, 194, 0);
        for (rx, ry, col) in [
            (r * 0.985, r * 0.925, zero_col),
            (r * 1.000, r * 0.940, mid_col),
            (r * 1.016, r * 0.956, zero_col),
        ] {
            let lx = rx * ca;
            let ly = ry * sa;
            let pos = Pos2::new(c.x + lx * ct - ly * st, c.y + lx * st + ly * ct);
            limb_mesh.vertices.push(egui::epaint::Vertex { pos, uv: white_uv, color: col });
        }
        if i > 0 {
            let b = (i * 3) as u32;
            let p = b - 3;
            limb_mesh.indices.extend_from_slice(&[p, b, p + 1, p + 1, b, b + 1]);
            limb_mesh.indices.extend_from_slice(&[p + 1, b + 1, p + 2, p + 2, b + 1, b + 2]);
        }
    }
    painter.add(egui::Shape::mesh(limb_mesh));

    // Front half of rings crossing cleanly in front of the sphere
    paint_ring_arc_mesh(painter, c, r * 1.32, r * 0.30, r * 1.58, r * 0.36, tilt, 0.0, PI, 52, (168, 154, 136), 95);
    paint_ring_arc_mesh(painter, c, r * 1.60, r * 0.37, r * 2.12, r * 0.49, tilt, 0.0, PI, 52, (236, 214, 176), 175);
    paint_ring_arc_mesh(painter, c, r * 2.26, r * 0.52, r * 2.66, r * 0.61, tilt, 0.0, PI, 52, (194, 186, 174), 135);

    // Orbiting moon Titan with matching directional shading
    let ma = t * 0.16 + 0.8;
    let mx = c.x + r * 3.05 * ma.cos();
    let my = c.y + r * 0.82 * ma.sin() - r * 0.25;
    let mc = Pos2::new(mx, my);
    let tr = (r * 0.085).max(5.5);
    paint_soft_glow_orb(painter, mc, tr * 2.4, (236, 188, 118), 10.0);
    painter.circle_filled(mc, tr, Color32::from_rgb(184, 142, 88));
    paint_soft_glow_orb(painter, Pos2::new(mc.x - tr * 0.32, mc.y - tr * 0.28), tr * 0.85, (252, 228, 182), 20.0);
    paint_soft_glow_orb(painter, Pos2::new(mc.x + tr * 0.42, mc.y + tr * 0.38), tr * 0.9, (12, 10, 14), 22.0);
}

/// 3. Rich multi-hue cosmic nebula with layered gas blooms, curving dust filaments, and hero stars.
pub fn paint_nebula(painter: &egui::Painter, rect: Rect, t: f32) {
    painter.rect_filled(rect, 0.0, Color32::from_rgb(6, 5, 15));
    let span = rect.width().max(rect.height());

    let clouds = [
        (0.24_f32, 0.32_f32, 0.44_f32, (186, 52, 168), 16.0_f32, 0.14_f32),
        (0.70, 0.28, 0.42, (36, 186, 214), 15.0, 0.11),
        (0.50, 0.56, 0.48, (92, 62, 226), 17.0, 0.12),
        (0.78, 0.72, 0.38, (232, 92, 128), 14.0, 0.16),
        (0.32, 0.74, 0.40, (42, 126, 232), 14.0, 0.13),
        (0.54, 0.44, 0.28, (255, 188, 108), 12.0, 0.18),
    ];
    for (i, (fx, fy, fr, rgb, alpha, spd)) in clouds.iter().enumerate() {
        let px = rect.left() + rect.width() * (fx + 0.04 * (t * spd + i as f32).sin());
        let py = rect.top() + rect.height() * (fy + 0.04 * (t * spd * 0.8 + i as f32 * 1.4).cos());
        paint_soft_glow_orb(painter, Pos2::new(px, py), span * fr, *rgb, *alpha);
    }

    paint_aurora_ribbon(painter, rect, 0.38, 0.09, 0.17, 1.05, t * 0.20 + 0.6, (216, 86, 184), 40);
    paint_aurora_ribbon(painter, rect, 0.58, 0.10, 0.18, 1.15, t * 0.16 + 3.1, (54, 198, 228), 36);
    paint_stars(painter, rect, t, 220, 0.001, 300);
}

/// 4. Animated Solar System with glowing Sun, corona bloom, elliptical orbits, and shaded orbiting planets.
pub fn paint_solar_system(painter: &egui::Painter, rect: Rect, t: f32) {
    painter.rect_filled(rect, 0.0, Color32::from_rgb(5, 7, 15));
    paint_stars(painter, rect, t, 150, 0.0008, 400);

    let sun = Pos2::new(rect.left() + rect.width() * 0.36, rect.top() + rect.height() * 0.50);
    let unit = rect.width().min(rect.height());

    // Soft multi-layered solar corona
    let pulse = 1.0 + 0.04 * (t * 1.1).sin();
    paint_soft_glow_orb(painter, sun, unit * 0.42 * pulse, (255, 134, 42), 14.0);
    paint_soft_glow_orb(painter, sun, unit * 0.22 * pulse, (255, 198, 86), 24.0);
    painter.circle_filled(sun, unit * 0.068, Color32::from_rgb(255, 228, 146));
    painter.circle_filled(Pos2::new(sun.x - 4.0, sun.y - 4.0), unit * 0.048, Color32::from_rgb(255, 248, 214));

    let orbits = [
        (0.15_f32, 0.075_f32, 0.52_f32, 6.0_f32, Color32::from_rgb(168, 162, 156), 0.2, false), // Mercury
        (0.24, 0.118, 0.32, 10.5, Color32::from_rgb(66, 152, 238), 1.6, false),                // Earth
        (0.34, 0.165, 0.22, 8.0, Color32::from_rgb(218, 104, 72), 2.9, false),                 // Mars
        (0.47, 0.226, 0.13, 18.0, Color32::from_rgb(224, 188, 134), 4.1, true),                // Ringed Giant
        (0.60, 0.285, 0.085, 12.5, Color32::from_rgb(76, 178, 226), 5.3, false),               // Neptune
    ];

    for (i, (rx_f, ry_f, spd, pr, col, ph, ringed)) in orbits.iter().enumerate() {
        let rx = unit * rx_f * 1.15;
        let ry = unit * ry_f * 1.15;
        // Faint elliptical orbit track
        let segs = 64usize;
        let mut pts = Vec::with_capacity(segs + 1);
        for s in 0..=segs {
            let a = (s as f32 / segs as f32) * TAU;
            pts.push(Pos2::new(sun.x + rx * a.cos(), sun.y + ry * a.sin()));
        }
        painter.add(egui::Shape::closed_line(pts, Stroke::new(0.9, Color32::from_rgba_unmultiplied(142, 166, 206, 42))));

        let ang = ph + t * spd;
        let pp = Pos2::new(sun.x + rx * ang.cos(), sun.y + ry * ang.sin());
        if *ringed {
            paint_ring_arc_mesh(painter, pp, pr * 1.25, pr * 0.34, pr * 2.05, pr * 0.56, -0.28, 0.0, TAU, 36, (226, 206, 168), 140);
        }
        paint_soft_glow_orb(painter, pp, pr * 2.2, (col.r(), col.g(), col.b()), 10.0);
        painter.circle_filled(pp, *pr, *col);
        // Subtle sunlit edge pointing toward sun
        let dx = sun.x - pp.x;
        let dy = sun.y - pp.y;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        painter.circle_filled(
            Pos2::new(pp.x + dx / len * pr * 0.28, pp.y + dy / len * pr * 0.28),
            pr * 0.52,
            Color32::from_rgba_unmultiplied(255, 248, 224, 95),
        );
        // Orbiting Moon for Earth
        if i == 1 {
            let ma = t * 1.8;
            let mp = Pos2::new(pp.x + (pr + 8.0) * ma.cos(), pp.y + (pr + 4.0) * ma.sin());
            painter.circle_filled(mp, 2.3, Color32::from_rgb(214, 218, 224));
        }
    }
}

/// 5. Deep night sky with tilted Milky Way dust band and repeating glowing diagonal shooting stars.
pub fn paint_meteor_shower(painter: &egui::Painter, rect: Rect, t: f32) {
    painter.rect_filled(rect, 0.0, Color32::from_rgb(5, 7, 15));

    // Tilted diagonal Milky Way dust wash
    paint_soft_glow_orb(painter, Pos2::new(rect.left() + rect.width() * 0.26, rect.top() + rect.height() * 0.72), rect.width() * 0.42, (62, 86, 168), 10.0);
    paint_soft_glow_orb(painter, Pos2::new(rect.left() + rect.width() * 0.52, rect.top() + rect.height() * 0.48), rect.width() * 0.40, (98, 72, 186), 11.0);
    paint_soft_glow_orb(painter, Pos2::new(rect.left() + rect.width() * 0.78, rect.top() + rect.height() * 0.24), rect.width() * 0.36, (44, 152, 198), 10.0);
    paint_stars(painter, rect, t, 210, 0.0008, 500);

    // 7 staggered diagonal meteors with smooth tapered plasma trails
    let white_uv = egui::pos2(0.0, 0.0);
    for m in 0..7u32 {
        let cycle = 3.2 + star_hash(m * 17 + 5) * 3.8;
        let offset = star_hash(m * 29 + 11) * cycle;
        let local_t = (t + offset) % cycle;
        let travel_dur = 1.05 + star_hash(m * 43 + 3) * 0.45;
        if local_t > travel_dur {
            continue;
        }
        let u = local_t / travel_dur;
        let fade = (u * PI).sin().clamp(0.0, 1.0);

        let sx = rect.left() + rect.width() * (0.28 + star_hash(m * 53 + 7) * 0.78);
        let sy = rect.top() + rect.height() * (-0.06 + star_hash(m * 61 + 13) * 0.48);
        let dist = rect.width().max(rect.height()) * (0.34 + star_hash(m * 73) * 0.14);
        let dir = egui::vec2(-0.84, 0.54);
        let head = Pos2::new(sx, sy) + dir * (dist * u);
        let tail_len = (105.0 + star_hash(m * 89) * 85.0) * (0.65 + 0.35 * fade);
        let tail = head - dir * tail_len;
        let perp = egui::vec2(-dir.y, dir.x);

        let head_alpha = (235.0 * fade) as u8;
        let tint = if m % 3 == 0 { (128, 232, 255) } else if m % 3 == 1 { (206, 186, 255) } else { (255, 224, 178) };

        let mut mesh = egui::Mesh::default();
        let hw = 2.4;
        mesh.vertices.push(egui::epaint::Vertex { pos: head + perp * hw, uv: white_uv, color: Color32::from_rgba_unmultiplied(tint.0, tint.1, tint.2, head_alpha) });
        mesh.vertices.push(egui::epaint::Vertex { pos: head - perp * hw, uv: white_uv, color: Color32::from_rgba_unmultiplied(tint.0, tint.1, tint.2, head_alpha) });
        mesh.vertices.push(egui::epaint::Vertex { pos: tail, uv: white_uv, color: Color32::from_rgba_unmultiplied(tint.0, tint.1, tint.2, 0) });
        mesh.indices.extend_from_slice(&[0, 1, 2]);
        painter.add(egui::Shape::mesh(mesh));

        painter.circle_filled(head, 5.2, Color32::from_rgba_unmultiplied(tint.0, tint.1, tint.2, head_alpha / 3));
        painter.circle_filled(head, 2.2, Color32::from_rgba_unmultiplied(255, 255, 255, head_alpha));
    }
}
