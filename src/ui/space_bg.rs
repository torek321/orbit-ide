use std::f32::consts::{PI, TAU};
use std::time::Instant;

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

use crate::types::BackgroundKind;

const MAX_PARTICLES: usize = 160;
const MAX_WAVES: usize = 14;
const MAX_METEORS: usize = 8;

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

#[derive(Clone, Copy)]
enum ParticleMode {
    Radial,
    GravityPull { attractor: Pos2 },
    UpwardFloat,
    SoftBokeh,
}

#[derive(Clone)]
struct SparkParticle {
    pos: Pos2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    rgb: (u8, u8, u8),
    star_spike: bool,
    mode: ParticleMode,
}

#[derive(Clone)]
struct ShockWave {
    center: Pos2,
    age: f32,
    life: f32,
    max_radius: f32,
    thickness: f32,
    rgb: (u8, u8, u8),
    double_ring: bool,
}

#[derive(Clone)]
struct InteractiveMeteor {
    start: Pos2,
    target: Pos2,
    age: f32,
    life: f32,
    tail_len: f32,
    tint: (u8, u8, u8),
    burst_done: bool,
}

/// Live interactive simulation layer for pointer parallax, ambient physics, and click reactions.
pub struct InteractiveState {
    particles: Vec<SparkParticle>,
    waves: Vec<ShockWave>,
    meteors: Vec<InteractiveMeteor>,
    pub mouse_norm: Vec2,
    mouse_target: Vec2,
    last_tick: Instant,
    seed_seq: u32,
}

impl Default for InteractiveState {
    fn default() -> Self {
        Self::new()
    }
}

impl InteractiveState {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            waves: Vec::new(),
            meteors: Vec::new(),
            mouse_norm: Vec2::ZERO,
            mouse_target: Vec2::ZERO,
            last_tick: Instant::now(),
            seed_seq: 1,
        }
    }

    pub fn has_active_effects(&self) -> bool {
        !self.particles.is_empty() || !self.waves.is_empty() || !self.meteors.is_empty()
    }

    pub fn clear(&mut self) {
        self.particles.clear();
        self.waves.clear();
        self.meteors.clear();
    }

    fn next_rand(&mut self) -> f32 {
        self.seed_seq = self.seed_seq.wrapping_add(1);
        star_hash(self.seed_seq.wrapping_mul(2654435761))
    }

    pub fn set_pointer(&mut self, hover: Option<Pos2>, rect: Rect) {
        if let Some(p) = hover {
            if rect.width() > 1.0 && rect.height() > 1.0 {
                let nx = ((p.x - rect.left()) / rect.width() * 2.0 - 1.0).clamp(-1.0, 1.0);
                let ny = ((p.y - rect.top()) / rect.height() * 2.0 - 1.0).clamp(-1.0, 1.0);
                self.mouse_target = Vec2::new(nx, ny);
                return;
            }
        }
        self.mouse_target = Vec2::ZERO;
    }

    /// Triggers a theme-specific interactive visual reaction at `pos`.
    pub fn spawn_click(&mut self, kind: BackgroundKind, pos: Pos2, rect: Rect) {
        let min_dim = rect.width().min(rect.height()).max(300.0);
        match kind {
            BackgroundKind::None => return,
            BackgroundKind::AnimatedBlackHole => {
                // Match event horizon center in `assets/backgrounds/black_hole.jpg`
                let bh = Pos2::new(rect.left() + rect.width() * 0.57, rect.top() + rect.height() * 0.48);
                self.push_wave(ShockWave {
                    center: pos,
                    age: 0.0,
                    life: 1.05,
                    max_radius: min_dim * 0.24,
                    thickness: 2.8,
                    rgb: (255, 192, 102),
                    double_ring: true,
                });
                for _ in 0..24 {
                    let ang = self.next_rand() * TAU;
                    let spd = 135.0 + self.next_rand() * 210.0;
                    let to_bh = bh - pos;
                    let tang_spd = 95.0 + self.next_rand() * 90.0;
                    let tang = if to_bh.length() > 1.0 {
                        Vec2::new(-to_bh.y, to_bh.x).normalized() * tang_spd
                    } else {
                        Vec2::ZERO
                    };
                    let rgb = if self.next_rand() > 0.35 {
                        (255, 198, 108)
                    } else {
                        (255, 134, 72)
                    };
                    let life = 1.45 + self.next_rand() * 0.85;
                    let size = 1.5 + self.next_rand() * 1.9;
                    let star_spike = self.next_rand() > 0.72;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    let start_off = 10.0 + self.next_rand() * 24.0;
                    self.push_particle(SparkParticle {
                        pos: pos + dir * start_off,
                        vel: dir * spd * 0.75 + tang,
                        age: 0.0,
                        life,
                        size,
                        rgb,
                        star_spike,
                        mode: ParticleMode::GravityPull { attractor: bh },
                    });
                }
            }
            BackgroundKind::AnimatedSaturn => {
                self.push_wave(ShockWave {
                    center: pos,
                    age: 0.0,
                    life: 1.15,
                    max_radius: min_dim * 0.26,
                    thickness: 2.0,
                    rgb: (146, 196, 255),
                    double_ring: true,
                });
                for i in 0..22 {
                    let ang = (i as f32 / 22.0) * TAU + self.next_rand() * 0.3;
                    let spd = 115.0 + self.next_rand() * 195.0;
                    let rgb = if self.next_rand() > 0.45 {
                        (242, 226, 188)
                    } else {
                        (158, 206, 255)
                    };
                    let life = 1.15 + self.next_rand() * 0.8;
                    let size = 1.4 + self.next_rand() * 1.8;
                    let star_spike = self.next_rand() > 0.56;
                    let vel = Vec2::new(ang.cos() * spd * 1.55, ang.sin() * spd * 0.48);
                    let start_off = 0.08 + self.next_rand() * 0.08;
                    self.push_particle(SparkParticle {
                        pos: pos + vel * start_off,
                        // Flatten vertically to echo Saturn's icy ring plane
                        vel,
                        age: 0.0,
                        life,
                        size,
                        rgb,
                        star_spike,
                        mode: ParticleMode::Radial,
                    });
                }
            }
            BackgroundKind::AnimatedNebula => {
                self.push_wave(ShockWave {
                    center: pos,
                    age: 0.0,
                    life: 1.35,
                    max_radius: min_dim * 0.28,
                    thickness: 2.4,
                    rgb: (255, 186, 118),
                    double_ring: false,
                });
                // Warm amber/blue stellar nursery dust puffs
                for _ in 0..5 {
                    let ang = self.next_rand() * TAU;
                    let spd = 38.0 + self.next_rand() * 64.0;
                    let rgb = if self.next_rand() > 0.45 {
                        (255, 168, 92)
                    } else {
                        (88, 178, 255)
                    };
                    let life = 1.6 + self.next_rand() * 0.6;
                    let size = 32.0 + self.next_rand() * 38.0;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    self.push_particle(SparkParticle {
                        pos: pos + dir * 12.0,
                        vel: dir * spd,
                        age: 0.0,
                        life,
                        size,
                        rgb,
                        star_spike: false,
                        mode: ParticleMode::SoftBokeh,
                    });
                }
                for _ in 0..18 {
                    let ang = self.next_rand() * TAU;
                    let spd = 125.0 + self.next_rand() * 215.0;
                    let rgb = if self.next_rand() > 0.5 {
                        (255, 232, 182)
                    } else {
                        (182, 224, 255)
                    };
                    let life = 1.2 + self.next_rand() * 0.7;
                    let size = 1.6 + self.next_rand() * 1.9;
                    let star_spike = self.next_rand() > 0.42;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    let off = 12.0 + self.next_rand() * 24.0;
                    self.push_particle(SparkParticle {
                        pos: pos + dir * off,
                        vel: dir * spd,
                        age: 0.0,
                        life,
                        size,
                        rgb,
                        star_spike,
                        mode: ParticleMode::Radial,
                    });
                }
            }
            BackgroundKind::AnimatedSolarSystem => {
                self.push_wave(ShockWave {
                    center: pos,
                    age: 0.0,
                    life: 1.15,
                    max_radius: min_dim * 0.25,
                    thickness: 2.2,
                    rgb: (255, 198, 96),
                    double_ring: true,
                });
                for _ in 0..20 {
                    let ang = self.next_rand() * TAU;
                    let spd = 135.0 + self.next_rand() * 220.0;
                    let tint_r = self.next_rand();
                    let rgb = if tint_r < 0.45 {
                        (255, 188, 78)
                    } else if tint_r < 0.75 {
                        (126, 208, 255)
                    } else {
                        (255, 240, 196)
                    };
                    let life = 1.0 + self.next_rand() * 0.65;
                    let size = 1.5 + self.next_rand() * 1.9;
                    let star_spike = self.next_rand() > 0.62;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    let off = 10.0 + self.next_rand() * 22.0;
                    self.push_particle(SparkParticle {
                        pos: pos + dir * off,
                        vel: dir * spd,
                        age: 0.0,
                        life,
                        size,
                        rgb,
                        star_spike,
                        mode: ParticleMode::Radial,
                    });
                }
            }
            BackgroundKind::AnimatedMeteorShower => {
                // Launch a vivid shooting fireball racing diagonally right through the clicked spot
                let start = Pos2::new(pos.x + rect.width() * 0.34, pos.y - rect.height() * 0.24);
                let tint = if self.next_rand() > 0.45 {
                    (190, 232, 255)
                } else {
                    (255, 224, 162)
                };
                let tail_len = 155.0 + self.next_rand() * 70.0;
                if self.meteors.len() >= MAX_METEORS {
                    self.meteors.remove(0);
                }
                self.meteors.push(InteractiveMeteor {
                    start,
                    target: pos,
                    age: 0.0,
                    life: 0.42,
                    tail_len,
                    tint,
                    burst_done: false,
                });
            }
            BackgroundKind::AnimatedAurora => {
                self.push_wave(ShockWave {
                    center: pos,
                    age: 0.0,
                    life: 1.25,
                    max_radius: min_dim * 0.26,
                    thickness: 2.2,
                    rgb: (72, 242, 178),
                    double_ring: true,
                });
                for _ in 0..20 {
                    let spread_x = (self.next_rand() - 0.5) * 260.0;
                    let up_y = -(95.0 + self.next_rand() * 195.0);
                    let rgb = if self.next_rand() > 0.35 {
                        (62, 244, 178)
                    } else {
                        (182, 128, 255)
                    };
                    let life = 1.3 + self.next_rand() * 0.75;
                    let size = 1.6 + self.next_rand() * 2.0;
                    let star_spike = self.next_rand() > 0.65;
                    let ox = (self.next_rand() - 0.5) * 32.0;
                    let oy = -self.next_rand() * 18.0;
                    self.push_particle(SparkParticle {
                        pos: pos + Vec2::new(ox, oy),
                        vel: Vec2::new(spread_x, up_y),
                        age: 0.0,
                        life,
                        size,
                        rgb,
                        star_spike,
                        mode: ParticleMode::UpwardFloat,
                    });
                }
            }
            BackgroundKind::AnimatedStarfield => {
                // Gravitational Einstein lensing ring + crisp JWST 6-point bursts
                self.push_wave(ShockWave {
                    center: pos,
                    age: 0.0,
                    life: 1.1,
                    max_radius: min_dim * 0.22,
                    thickness: 1.8,
                    rgb: (132, 212, 255),
                    double_ring: true,
                });
                for _ in 0..22 {
                    let ang = self.next_rand() * TAU;
                    let spd = 140.0 + self.next_rand() * 235.0;
                    let rgb = if self.next_rand() > 0.5 {
                        (168, 224, 255)
                    } else {
                        (255, 228, 194)
                    };
                    let life = 0.95 + self.next_rand() * 0.65;
                    let size = 1.5 + self.next_rand() * 1.8;
                    let star_spike = self.next_rand() > 0.40;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    let off = 14.0 + self.next_rand() * 28.0;
                    self.push_particle(SparkParticle {
                        pos: pos + dir * off,
                        vel: dir * spd,
                        age: 0.0,
                        life,
                        size,
                        rgb,
                        star_spike,
                        mode: ParticleMode::Radial,
                    });
                }
            }
            BackgroundKind::AnimatedGradient | BackgroundKind::CustomImage => {
                self.push_wave(ShockWave {
                    center: pos,
                    age: 0.0,
                    life: 1.15,
                    max_radius: min_dim * 0.23,
                    thickness: 2.4,
                    rgb: (96, 218, 212),
                    double_ring: true,
                });
                for _ in 0..6 {
                    let ang = self.next_rand() * TAU;
                    let spd = 22.0 + self.next_rand() * 48.0;
                    let rgb = if self.next_rand() > 0.5 {
                        (62, 206, 186)
                    } else {
                        (154, 118, 248)
                    };
                    let life = 1.35 + self.next_rand() * 0.65;
                    let size = 18.0 + self.next_rand() * 24.0;
                    self.push_particle(SparkParticle {
                        pos,
                        vel: Vec2::new(ang.cos(), ang.sin()) * spd,
                        age: 0.0,
                        life,
                        size,
                        rgb,
                        star_spike: false,
                        mode: ParticleMode::SoftBokeh,
                    });
                }
            }
        }
    }

    fn push_particle(&mut self, p: SparkParticle) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.remove(0);
        }
        self.particles.push(p);
    }

    fn push_wave(&mut self, w: ShockWave) {
        if self.waves.len() >= MAX_WAVES {
            self.waves.remove(0);
        }
        self.waves.push(w);
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32().clamp(0.001, 0.05);
        self.last_tick = now;
        self.step(dt);
    }

    pub fn step(&mut self, dt: f32) {
        // Smooth mouse parallax interpolation
        let blend = (dt * 4.5).clamp(0.0, 1.0);
        self.mouse_norm += (self.mouse_target - self.mouse_norm) * blend;

        for w in &mut self.waves {
            w.age += dt;
        }
        self.waves.retain(|w| w.age < w.life);

        let mut impact_bursts = Vec::new();
        for m in &mut self.meteors {
            m.age += dt;
            if m.age >= m.life && !m.burst_done {
                m.burst_done = true;
                impact_bursts.push((m.target, m.tint));
            }
        }
        self.meteors.retain(|m| m.age < m.life + 0.12);

        for (pos, tint) in impact_bursts {
            self.push_wave(ShockWave {
                center: pos,
                age: 0.0,
                life: 0.85,
                max_radius: 120.0,
                thickness: 2.0,
                rgb: tint,
                double_ring: true,
            });
            for _ in 0..18 {
                let ang = self.next_rand() * TAU;
                let spd = 95.0 + self.next_rand() * 195.0;
                let life = 0.8 + self.next_rand() * 0.55;
                let size = 1.4 + self.next_rand() * 1.8;
                let star_spike = self.next_rand() > 0.60;
                let dir = Vec2::new(ang.cos(), ang.sin());
                self.push_particle(SparkParticle {
                    pos: pos + dir * 8.0,
                    vel: dir * spd,
                    age: 0.0,
                    life,
                    size,
                    rgb: tint,
                    star_spike,
                    mode: ParticleMode::Radial,
                });
            }
        }

        for p in &mut self.particles {
            p.age += dt;
            match p.mode {
                ParticleMode::Radial => {
                    p.vel *= (1.0 - dt * 0.85).max(0.0);
                }
                ParticleMode::GravityPull { attractor } => {
                    let to = attractor - p.pos;
                    let dist = to.length().max(24.0);
                    let dir = to / dist;
                    // Real gravitational pull + subtle swirl so sparks spiral into the event horizon
                    let pull = 290.0;
                    let swirl = Vec2::new(-dir.y, dir.x) * 85.0;
                    p.vel += (dir * pull + swirl) * dt;
                    p.vel *= (1.0 - dt * 0.5).max(0.0);
                    if dist < 26.0 {
                        p.age = p.life; // swallowed by event horizon
                    }
                }
                ParticleMode::UpwardFloat => {
                    p.vel.x *= (1.0 - dt * 0.7).max(0.0);
                    p.vel.y -= 24.0 * dt;
                }
                ParticleMode::SoftBokeh => {
                    p.vel *= (1.0 - dt * 0.9).max(0.0);
                    p.size += 18.0 * dt;
                }
            }
            p.pos += p.vel * dt;
        }
        self.particles.retain(|p| p.age < p.life);
    }

    pub fn paint_effects(&self, painter: &egui::Painter) {
        let white_uv = egui::pos2(0.0, 0.0);

        // 1. Expanding translucent shockwave rings with soft halo glow
        for w in &self.waves {
            let u = (w.age / w.life).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - u).powi(3);
            let rad = w.max_radius * ease;
            let fade = (1.0 - u).powf(1.55);
            let a = (138.0 * fade) as u8;
            let halo_a = (36.0 * fade) as u8;
            let halo_col = Color32::from_rgba_unmultiplied(w.rgb.0, w.rgb.1, w.rgb.2, halo_a);
            let col = Color32::from_rgba_unmultiplied(w.rgb.0, w.rgb.1, w.rgb.2, a);
            let core_w = (w.thickness * (1.0 - u * 0.55)).max(0.8);
            painter.circle_stroke(w.center, rad, Stroke::new(core_w * 3.8, halo_col));
            painter.circle_stroke(w.center, rad, Stroke::new(core_w, col));
            if w.double_ring && rad > 14.0 {
                let inner_a = (68.0 * fade) as u8;
                painter.circle_stroke(
                    w.center,
                    rad * 0.66,
                    Stroke::new(0.95_f32, Color32::from_rgba_unmultiplied(w.rgb.0, w.rgb.1, w.rgb.2, inner_a)),
                );
            }
        }

        // 2. Interactive meteor strikes
        for m in &self.meteors {
            let u = (m.age / m.life).clamp(0.0, 1.0);
            let head = Pos2::new(
                m.start.x + (m.target.x - m.start.x) * u,
                m.start.y + (m.target.y - m.start.y) * u,
            );
            let delta = m.target - m.start;
            let dir = if delta.length() > 1.0 { delta.normalized() } else { Vec2::new(-0.8, 0.6) };
            let tail = head - dir * m.tail_len;
            let perp = Vec2::new(-dir.y, dir.x);
            let fade = if m.age > m.life {
                (1.0 - (m.age - m.life) / 0.12).clamp(0.0, 1.0)
            } else {
                (u * 4.0).clamp(0.0, 1.0)
            };
            let head_a = (245.0 * fade) as u8;
            let hw = 2.8_f32;
            let mut mesh = egui::Mesh::default();
            mesh.vertices.push(egui::epaint::Vertex {
                pos: head + perp * hw,
                uv: white_uv,
                color: Color32::from_rgba_unmultiplied(m.tint.0, m.tint.1, m.tint.2, head_a),
            });
            mesh.vertices.push(egui::epaint::Vertex {
                pos: head - perp * hw,
                uv: white_uv,
                color: Color32::from_rgba_unmultiplied(m.tint.0, m.tint.1, m.tint.2, head_a),
            });
            mesh.vertices.push(egui::epaint::Vertex {
                pos: tail,
                uv: white_uv,
                color: Color32::from_rgba_unmultiplied(m.tint.0, m.tint.1, m.tint.2, 0),
            });
            mesh.indices.extend_from_slice(&[0, 1, 2]);
            painter.add(egui::Shape::mesh(mesh));
            painter.circle_filled(head, 6.5, Color32::from_rgba_unmultiplied(m.tint.0, m.tint.1, m.tint.2, head_a / 3));
            painter.circle_filled(head, 2.6, Color32::from_rgba_unmultiplied(255, 255, 255, head_a));
        }

        // 3. Sparks, orbiting plasma, newborn stars & bokeh blooms
        for p in &self.particles {
            let u = (p.age / p.life).clamp(0.0, 1.0);
            let fade = if matches!(p.mode, ParticleMode::SoftBokeh) {
                (u * PI).sin().clamp(0.0, 1.0)
            } else {
                (1.0 - u).powf(1.3)
            };
            if matches!(p.mode, ParticleMode::SoftBokeh) {
                crate::ui::background::paint_soft_glow_orb(painter, p.pos, p.size, p.rgb, 11.0 * fade);
                continue;
            }
            let alpha = (240.0 * fade) as u8;
            let glow_col = Color32::from_rgba_unmultiplied(p.rgb.0, p.rgb.1, p.rgb.2, alpha / 3);
            let core_col = Color32::from_rgba_unmultiplied(p.rgb.0, p.rgb.1, p.rgb.2, alpha);
            painter.circle_filled(p.pos, p.size * 2.1, glow_col);
            painter.circle_filled(p.pos, p.size * 0.9, Color32::from_rgba_unmultiplied(255, 255, 255, alpha));
            if p.star_spike {
                let fl = p.size * 4.5 * fade.max(0.25);
                let st = Stroke::new(1.0_f32, core_col);
                painter.line_segment([Pos2::new(p.pos.x - fl, p.pos.y), Pos2::new(p.pos.x + fl, p.pos.y)], st);
                painter.line_segment([Pos2::new(p.pos.x, p.pos.y - fl), Pos2::new(p.pos.x, p.pos.y + fl)], st);
            }
        }
    }
}

/// Delicate pinpoint twinkle overlay drawn subtly on top of real space photos when animations are enabled.
pub fn paint_ambient_twinkles(painter: &egui::Painter, rect: Rect, t: f32, count: u32, seed_offset: u32) {
    for i in 0..count {
        let base = i + seed_offset;
        let h1 = star_hash(base * 13 + 7);
        let h2 = star_hash(base * 29 + 19);
        let h3 = star_hash(base * 47 + 31);
        let h4 = star_hash(base * 67 + 53);

        let wave = (t * (0.85 + h3 * 1.9) + h4 * TAU).sin().max(0.0);
        let twinkle = wave * wave;
        if twinkle < 0.08 {
            continue;
        }
        let radius = if h4 > 0.86 { 1.6 } else { 0.95 };
        let alpha = (twinkle * (70.0 + 90.0 * h3)).clamp(0.0, 155.0) as u8;
        let col = if i % 7 == 0 {
            Color32::from_rgba_unmultiplied(186, 224, 255, alpha)
        } else if i % 11 == 0 {
            Color32::from_rgba_unmultiplied(255, 226, 186, alpha)
        } else {
            Color32::from_rgba_unmultiplied(245, 248, 255, alpha)
        };
        let pos = Pos2::new(rect.left() + h1 * rect.width(), rect.top() + h2 * rect.height());
        painter.circle_filled(pos, radius, col);
        if h4 > 0.95 && twinkle > 0.55 {
            let fl = radius * 4.2 * twinkle;
            let st = Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha / 2));
            painter.line_segment([Pos2::new(pos.x - fl, pos.y), Pos2::new(pos.x + fl, pos.y)], st);
            painter.line_segment([Pos2::new(pos.x, pos.y - fl), Pos2::new(pos.x, pos.y + fl)], st);
        }
    }
}

/// Theme-specific continuous ambient animation layered cleanly over each real HD photograph.
pub fn paint_ambient_layer(
    painter: &egui::Painter,
    kind: BackgroundKind,
    rect: Rect,
    t: f32,
    mouse_norm: Vec2,
) {
    match kind {
        BackgroundKind::AnimatedBlackHole => {
            paint_ambient_twinkles(painter, rect, t, 46, 100);
            let bh = Pos2::new(
                rect.left() + rect.width() * (0.57 - mouse_norm.x * 0.012),
                rect.top() + rect.height() * (0.48 - mouse_norm.y * 0.012),
            );
            let r = rect.width().min(rect.height()) * 0.21;
            let tilt = -0.24_f32;
            let (st, ct) = tilt.sin_cos();
            // Subtle breathing glow around accretion ring
            let pulse = 0.8 + 0.2 * (t * 1.1).sin();
            crate::ui::background::paint_soft_glow_orb(painter, bh, r * 1.65 * pulse, (255, 168, 72), 7.5);
            // Orbiting incandescent plasma motes along the tilted accretion plane
            for i in 0..22u32 {
                let spd = 0.34 + star_hash(i * 17) * 0.42;
                let ang = t * spd + star_hash(i * 23) * TAU;
                let rad = r * (0.88 + star_hash(i * 37) * 1.25);
                let lx = rad * ang.cos();
                let ly = rad * 0.24 * ang.sin();
                let pos = Pos2::new(bh.x + lx * ct - ly * st, bh.y + lx * st + ly * ct);
                let a = (60.0 + 130.0 * (0.5 + 0.5 * (-ang.cos()))) as u8;
                painter.circle_filled(
                    pos,
                    1.2 + star_hash(i * 43) * 1.5,
                    Color32::from_rgba_unmultiplied(255, 214, 146, a),
                );
            }
        }
        BackgroundKind::AnimatedSaturn => {
            paint_ambient_twinkles(painter, rect, t, 42, 200);
            let c = Pos2::new(
                rect.left() + rect.width() * (0.50 - mouse_norm.x * 0.012),
                rect.top() + rect.height() * (0.50 - mouse_norm.y * 0.012),
            );
            let r = rect.width().min(rect.height()) * 0.22;
            // Subtle icy sapphire breathing glow along the outer E-ring
            crate::ui::background::paint_soft_glow_orb(
                painter,
                c,
                r * (2.15 + 0.08 * (t * 0.7).sin()),
                (118, 162, 245),
                4.5,
            );
            // Shimmering ice crystals drifting gently around Saturn's rings
            for i in 0..20u32 {
                let ang = t * (0.14 + star_hash(i * 13) * 0.14) + star_hash(i * 29) * TAU;
                let rx = r * (1.18 + star_hash(i * 41) * 1.25);
                let ry = rx * 0.26;
                let pos = Pos2::new(c.x + rx * ang.cos(), c.y + ry * ang.sin());
                let twinkle = (t * 2.1 + i as f32).sin().abs();
                let a = (50.0 + 115.0 * twinkle) as u8;
                painter.circle_filled(
                    pos,
                    1.0 + star_hash(i * 53) * 1.1,
                    Color32::from_rgba_unmultiplied(226, 232, 255, a),
                );
            }
        }
        BackgroundKind::AnimatedNebula => {
            paint_ambient_twinkles(painter, rect, t, 75, 300);
            // Gentle breathing dust wisps across the Carina Cliffs
            let p1 = Pos2::new(
                rect.left() + rect.width() * (0.30 + 0.05 * (t * 0.19).sin()),
                rect.top() + rect.height() * (0.58 + 0.04 * (t * 0.15).cos()),
            );
            let p2 = Pos2::new(
                rect.left() + rect.width() * (0.72 - 0.05 * (t * 0.17).cos()),
                rect.top() + rect.height() * (0.28 + 0.04 * (t * 0.21).sin()),
            );
            let span = rect.width().max(rect.height());
            crate::ui::background::paint_soft_glow_orb(painter, p1, span * 0.24, (255, 168, 86), 5.5);
            crate::ui::background::paint_soft_glow_orb(painter, p2, span * 0.22, (76, 166, 255), 5.0);
        }
        BackgroundKind::AnimatedSolarSystem => {
            paint_ambient_twinkles(painter, rect, t, 42, 400);
            // Warm pulsing solar corona anchored over the Sun on the lower-left
            let sun = Pos2::new(
                rect.left() + rect.width() * (0.04 - mouse_norm.x * 0.01),
                rect.top() + rect.height() * (0.88 - mouse_norm.y * 0.01),
            );
            let pulse = 1.0 + 0.07 * (t * 0.95).sin();
            crate::ui::background::paint_soft_glow_orb(painter, sun, rect.width() * 0.28 * pulse, (255, 168, 66), 8.0);
            // Slowly drifting interplanetary sunlit dust motes
            for i in 0..18u32 {
                let u = ((star_hash(i * 19) + t * (0.018 + star_hash(i * 31) * 0.02)) % 1.0 + 1.0) % 1.0;
                let v = (0.85 - u * 0.65 + (star_hash(i * 41) - 0.5) * 0.35).clamp(0.05, 0.95);
                let pos = Pos2::new(rect.left() + u * rect.width(), rect.top() + v * rect.height());
                let a = (45.0 + 95.0 * (u * PI).sin()) as u8;
                painter.circle_filled(pos, 1.2 + star_hash(i * 59) * 1.1, Color32::from_rgba_unmultiplied(255, 232, 182, a));
            }
        }
        BackgroundKind::AnimatedMeteorShower => {
            paint_ambient_twinkles(painter, rect, t, 64, 500);
            paint_shooting_stars(painter, rect, t);
        }
        BackgroundKind::AnimatedAurora => {
            paint_ambient_twinkles(painter, rect, t, 32, 600);
            // Undulating translucent emerald & violet aurora curtains along the upper limb
            paint_soft_curtain(painter, rect, 0.24, 0.032, 0.085, 1.15, t * 0.38, (52, 238, 166), 34);
            paint_soft_curtain(painter, rect, 0.21, 0.028, 0.068, 1.45, t * 0.29 + 2.0, (124, 152, 255), 24);
        }
        BackgroundKind::AnimatedStarfield => {
            paint_ambient_twinkles(painter, rect, t, 88, 700);
            // Faint drifting star-dust motes giving deep-space depth
            for i in 0..16u32 {
                let speed = 0.008 + star_hash(i * 11) * 0.012;
                let u = ((star_hash(i * 23) + t * speed) % 1.0 + 1.0) % 1.0;
                let v = ((star_hash(i * 37) + (t * 0.06 + i as f32).sin() * 0.015) % 1.0 + 1.0) % 1.0;
                let pos = Pos2::new(rect.left() + u * rect.width(), rect.top() + v * rect.height());
                let a = (40.0 + 80.0 * (u * PI).sin()) as u8;
                painter.circle_filled(pos, 1.1, Color32::from_rgba_unmultiplied(186, 224, 255, a));
            }
        }
        BackgroundKind::AnimatedGradient => {
            // Subtle cursor-following luminous orb
            let cursor = Pos2::new(
                rect.left() + rect.width() * (0.5 + mouse_norm.x * 0.45),
                rect.top() + rect.height() * (0.5 + mouse_norm.y * 0.45),
            );
            crate::ui::background::paint_soft_glow_orb(painter, cursor, rect.width().max(rect.height()) * 0.24, (74, 212, 198), 6.5);
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_soft_curtain(
    painter: &egui::Painter,
    rect: Rect,
    y_base: f32,
    amp: f32,
    half_height: f32,
    freq: f32,
    phase: f32,
    rgb: (u8, u8, u8),
    peak_alpha: u8,
) {
    let steps = 44usize;
    let mut mesh = egui::Mesh::default();
    let white_uv = egui::pos2(0.0, 0.0);
    let zero = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, 0);
    for s in 0..=steps {
        let u = s as f32 / steps as f32;
        let edge_fade = (u * PI).sin().powf(0.8);
        let x = rect.left() + u * rect.width();
        let wave = (u * TAU * freq + phase).sin() * amp * rect.height()
            - (u - 0.5).powi(2) * rect.height() * 0.14;
        let ym = rect.top() + rect.height() * y_base + wave;
        let hh = half_height * rect.height() * (0.75 + 0.25 * (u * TAU + phase * 0.6).cos());
        let mid = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, (peak_alpha as f32 * edge_fade) as u8);
        mesh.vertices.push(egui::epaint::Vertex { pos: Pos2::new(x, ym - hh), uv: white_uv, color: zero });
        mesh.vertices.push(egui::epaint::Vertex { pos: Pos2::new(x, ym), uv: white_uv, color: mid });
        mesh.vertices.push(egui::epaint::Vertex { pos: Pos2::new(x, ym + hh), uv: white_uv, color: zero });
        if s > 0 {
            let b = (s * 3) as u32;
            let p = b - 3;
            mesh.indices.extend_from_slice(&[p, b, p + 1, p + 1, b, b + 1]);
            mesh.indices.extend_from_slice(&[p + 1, b + 1, p + 2, p + 2, b + 1, b + 2]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Periodic diagonal shooting stars streaking across the dark upper sky of the Perseids photo.
pub fn paint_shooting_stars(painter: &egui::Painter, rect: Rect, t: f32) {
    let white_uv = egui::pos2(0.0, 0.0);
    for m in 0..5u32 {
        let cycle = 3.8 + star_hash(m * 17 + 5) * 4.0;
        let offset = star_hash(m * 29 + 11) * cycle;
        let local_t = (t + offset) % cycle;
        let travel_dur = 0.85 + star_hash(m * 43 + 3) * 0.35;
        if local_t > travel_dur {
            continue;
        }
        let u = local_t / travel_dur;
        let fade = (u * PI).sin().clamp(0.0, 1.0);

        let sx = rect.left() + rect.width() * (0.24 + star_hash(m * 53 + 7) * 0.65);
        let sy = rect.top() + rect.height() * (0.04 + star_hash(m * 61 + 13) * 0.30);
        let dist = rect.width().max(rect.height()) * (0.26 + star_hash(m * 73) * 0.14);
        let dir = egui::vec2(-0.82, 0.57);
        let head = Pos2::new(sx, sy) + dir * (dist * u);
        let tail_len = (105.0 + star_hash(m * 89) * 80.0) * (0.65 + 0.35 * fade);
        let tail = head - dir * tail_len;
        let perp = egui::vec2(-dir.y, dir.x);

        let head_alpha = (225.0 * fade) as u8;
        let tint = if m % 2 == 0 { (214, 236, 255) } else { (255, 232, 198) };

        let mut mesh = egui::Mesh::default();
        let hw = 1.9_f32;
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
            4.2,
            Color32::from_rgba_unmultiplied(tint.0, tint.1, tint.2, head_alpha / 3),
        );
        painter.circle_filled(
            head,
            1.8,
            Color32::from_rgba_unmultiplied(255, 255, 255, head_alpha),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_clicks_spawn_and_expire_cleanly() {
        let mut st = InteractiveState::new();
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 900.0));
        st.spawn_click(BackgroundKind::AnimatedBlackHole, Pos2::new(400.0, 400.0), rect);
        assert!(st.has_active_effects());
        assert!(!st.particles.is_empty());
        assert!(!st.waves.is_empty());
        for _ in 0..80 {
            st.step(0.05);
        }
        assert!(!st.has_active_effects());
    }

    #[test]
    fn meteor_shower_click_launches_projectile_and_bursts() {
        let mut st = InteractiveState::new();
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 900.0));
        st.spawn_click(BackgroundKind::AnimatedMeteorShower, Pos2::new(620.0, 380.0), rect);
        assert_eq!(st.meteors.len(), 1);
        for _ in 0..12 {
            st.step(0.05);
        }
        assert!(!st.particles.is_empty(), "meteor impact spawns spark burst");
    }

    #[test]
    fn interactive_effect_caps_prevent_unbounded_growth() {
        let mut st = InteractiveState::new();
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 900.0));
        for _ in 0..40 {
            st.spawn_click(BackgroundKind::AnimatedNebula, Pos2::new(500.0, 450.0), rect);
        }
        assert!(st.particles.len() <= MAX_PARTICLES);
        assert!(st.waves.len() <= MAX_WAVES);
    }
}
