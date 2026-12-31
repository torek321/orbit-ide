use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Rect, Vec2};
use eframe::egui_glow::{self, CallbackFn};
use eframe::glow::{self, HasContext};

use crate::types::BackgroundKind;
use crate::ui::space_bg;

/// Shader animation modes passed as `u_mode` to the GLSL fragment shader.
pub fn shader_mode_for_kind(kind: BackgroundKind) -> i32 {
    match kind.canonical() {
        BackgroundKind::AnimatedBlackHole => 1,
        BackgroundKind::AnimatedBlueEarth => 2,
        BackgroundKind::AnimatedMeteorShower => 3,
        BackgroundKind::AnimatedMonoBlackHole => 4,
        BackgroundKind::AnimatedNebula => 5,
        _ => 0,
    }
}

/// Returns embedded NASA SVS equirectangular day texture (`1280x640`) for real 3D Earth rotation.
pub fn earth_equirect_bytes() -> &'static [u8] {
    include_bytes!("../../assets/backgrounds/earth_equirect.jpg")
}

/// Returns embedded NASA SVS extracted satellite cloud mask (`1024x512`).
pub fn earth_clouds_bytes() -> &'static [u8] {
    include_bytes!("../../assets/backgrounds/earth_clouds.jpg")
}

struct GpuTex {
    tex: glow::Texture,
    w: i32,
    h: i32,
}

#[derive(Default)]
struct GlBgInner {
    initialized: bool,
    failed: bool,
    program: Option<glow::Program>,
    vao: Option<glow::VertexArray>,
    vbo: Option<glow::Buffer>,
    textures: HashMap<i32, GpuTex>,
    clouds_tex: Option<GpuTex>,
    uniforms: Option<UniformLocs>,
}

struct UniformLocs {
    u_tex: Option<glow::UniformLocation>,
    u_clouds: Option<glow::UniformLocation>,
    u_tex_size: Option<glow::UniformLocation>,
    u_res: Option<glow::UniformLocation>,
    u_time: Option<glow::UniformLocation>,
    u_mouse: Option<glow::UniformLocation>,
    u_dim: Option<glow::UniformLocation>,
    u_mode: Option<glow::UniformLocation>,
    u_click_count: Option<glow::UniformLocation>,
    u_clicks: [Option<glow::UniformLocation>; 4],
}

/// GPU-backed animated background shader renderer using `eframe::egui_glow`.
/// Safely falls back to standard `painter.image(...)` if shaders cannot compile on a driver.
#[derive(Clone, Default)]
pub struct BgShaderRenderer {
    inner: Arc<Mutex<GlBgInner>>,
}

pub struct ShaderDrawParams {
    pub kind: BackgroundKind,
    pub rect: Rect,
    pub time: f32,
    pub mouse_norm: Vec2,
    pub dim_opacity: f32,
    pub clicks: [[f32; 4]; 4],
    pub click_count: i32,
}

impl BgShaderRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if shader compilation failed permanently on this OpenGL driver.
    pub fn is_failed(&self) -> bool {
        self.inner.lock().map(|g| g.failed).unwrap_or(true)
    }

    /// Schedules a custom GLSL draw callback directly onto `LayerId::background()`.
    pub fn enqueue(&self, painter: &egui::Painter, params: ShaderDrawParams) -> bool {
        let mode = shader_mode_for_kind(params.kind);
        if mode == 0 || self.is_failed() {
            return false;
        }
        let rect = params.rect;
        let inner = self.inner.clone();
        let cb = CallbackFn::new(move |info, glow_painter| {
            let gl = glow_painter.gl();
            let mut state = match inner.lock() {
                Ok(s) => s,
                Err(_) => return,
            };
            if state.failed {
                return;
            }
            if !state.initialized {
                if let Err(e) = init_gl(gl, &mut state) {
                    eprintln!("[orbit-bg-shader] Fallback to image mode: {e}");
                    state.failed = true;
                    return;
                }
                state.initialized = true;
            }
            if let Err(e) = ensure_mode_textures(gl, &mut state, mode) {
                eprintln!("[orbit-bg-shader] Texture load error: {e}");
                return;
            }
            draw_frame(gl, &state, &info, mode, &params);
        });
        painter.add(egui::PaintCallback {
            rect,
            callback: Arc::new(cb),
        });
        true
    }
}

fn glsl_header(gl: &glow::Context) -> Result<&'static str, String> {
    let ver_str = unsafe { gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION) };
    let is_es = ver_str.contains(" ES ");
    let digits = ver_str
        .find(|c: char| c.is_ascii_digit())
        .map(|i| &ver_str[i..])
        .unwrap_or("1.40");
    let token = digits.split_whitespace().next().unwrap_or("1.40");
    let mut parts = token.split('.');
    let maj: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let min: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(40);
    if is_es {
        if maj >= 3 {
            Ok("#version 300 es\nprecision highp float;\n")
        } else {
            Err(format!("Unsupported GLSL ES version: {ver_str}"))
        }
    } else if maj > 1 || (maj == 1 && min >= 40) {
        Ok("#version 140\n")
    } else {
        Err(format!("Unsupported GLSL version: {ver_str}"))
    }
}

const VERT_BODY: &str = r#"
in vec2 a_pos;
out vec2 v_uv;
void main() {
    v_uv = a_pos * 0.5 + 0.5;
    gl_Position = vec4(a_pos, 0.0, 1.0);
}
"#;

const FRAG_BODY: &str = r#"
uniform sampler2D u_tex;
uniform sampler2D u_clouds;
uniform vec2 u_tex_size;
uniform vec2 u_res;
uniform float u_time;
uniform vec2 u_mouse;
uniform float u_dim;
uniform int u_mode;
uniform int u_click_count;
uniform vec4 u_clicks[4];

in vec2 v_uv;
out vec4 frag_color;

const float PI = 3.14159265359;
const float TAU = 6.28318530718;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    float a = hash12(i);
    float b = hash12(i + vec2(1.0, 0.0));
    float c = hash12(i + vec2(0.0, 1.0));
    float d = hash12(i + vec2(1.0, 1.0));
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
        v += a * vnoise(p);
        p = rot * p * 2.03 + vec2(17.1, 31.7);
        a *= 0.5;
    }
    return v;
}

vec2 cover_uv(vec2 suv, vec2 res, vec2 tex_sz, float zoom, vec2 pan) {
    float ra = res.x / max(res.y, 1.0);
    float ta = tex_sz.x / max(tex_sz.y, 1.0);
    vec2 base;
    if (ra > ta) {
        float h = ta / ra;
        base = vec2(suv.x, (suv.y - 0.5) * h + 0.5);
    } else {
        float w = ra / ta;
        base = vec2((suv.x - 0.5) * w + 0.5, suv.y);
    }
    base = (base - 0.5) / zoom + 0.5 + pan;
    return clamp(base, vec2(0.001), vec2(0.999));
}

// Converts screen UV ripple offsets into real pixel refraction + glow energy
vec3 click_lensing(vec2 suv, float aspect, out vec2 uv_offset) {
    uv_offset = vec2(0.0);
    vec3 glow = vec3(0.0);
    for (int i = 0; i < 4; i++) {
        if (i >= u_click_count) break;
        vec4 ck = u_clicks[i];
        float age = ck.z;
        float life = 1.15;
        if (age <= 0.0 || age >= life) continue;
        float u = age / life;
        vec2 d = suv - ck.xy;
        vec2 da = vec2(d.x * aspect, d.y);
        float dist = length(da);
        float wave_r = 0.02 + u * 0.28;
        float band = dist - wave_r;
        float env = exp(-(band * band) / 0.0012) * (1.0 - u) * (1.0 - u);
        vec2 dir = dist > 0.001 ? da / dist : vec2(0.0);
        uv_offset += vec2(dir.x / max(aspect, 0.5), dir.y) * sin(band * 72.0) * env * 0.022 * ck.w;
        glow += vec3(env * 0.16);
    }
    return glow;
}

// Procedural starfield layer for deep space behind 3D rotating Earth
vec3 starfield(vec2 suv, float aspect, float t) {
    vec3 col = vec3(0.006, 0.010, 0.022);
    // Faint cobalt nebula gradient behind globe
    float d0 = length(vec2((suv.x - 0.50) * aspect, suv.y - 0.50));
    col += vec3(0.014, 0.036, 0.085) * exp(-d0 * d0 * 2.1);
    for (int layer = 0; layer < 2; layer++) {
        float sc = layer == 0 ? 52.0 : 108.0;
        vec2 shift = u_mouse * (layer == 0 ? 0.008 : 0.016) + vec2(t * (layer == 0 ? 0.002 : 0.004), 0.0);
        vec2 grid = (suv * vec2(aspect, 1.0) + shift) * sc;
        vec2 id = floor(grid);
        vec2 gv = fract(grid) - 0.5;
        float h = hash12(id + float(layer) * 91.7);
        if (h > 0.968) {
            vec2 off = (vec2(hash12(id + 3.1), hash12(id + 7.4)) - 0.5) * 0.65;
            float d = length(gv - off);
            float tw = 0.55 + 0.45 * sin(t * (1.5 + h * 4.2) + h * 40.0);
            float rad = layer == 0 ? 0.11 : 0.085;
            float s = smoothstep(rad, 0.0, d) * tw;
            vec3 tint = h > 0.990 ? vec3(0.75, 0.88, 1.0) : (h > 0.980 ? vec3(1.0, 0.91, 0.78) : vec3(0.95, 0.97, 1.0));
            col += tint * s * (layer == 0 ? 0.95 : 0.65);
        }
    }
    return col;
}

// MODE 1: Horizonte de sucesos — real polar swirling plasma + Doppler beaming + click lens warp
vec3 render_event_horizon(vec2 suv, float aspect) {
    float t = u_time;
    float zoom = 1.04 + 0.012 * sin(t * 0.25);
    vec2 pan = u_mouse * 0.014;
    vec2 click_off;
    vec3 click_glow = click_lensing(suv, aspect, click_off);
    vec2 base_uv = cover_uv(suv + click_off, u_res, u_tex_size, zoom, pan);

    // Measured exact shadow center of assets/backgrounds/event_horizon.jpg
    vec2 c = vec2(0.498, 0.439);
    vec2 d = base_uv - c;
    vec2 pa = vec2(d.x * (16.0 / 9.0), d.y);
    float r = length(pa);
    float ang = atan(pa.y, pa.x);

    // Smooth dual-phase Keplerian tangential advection (no discontinuity at d.y == 0)
    float inner_shadow = 0.155;
    float disk_env = smoothstep(inner_shadow - 0.005, inner_shadow + 0.032, r) * (1.0 - smoothstep(0.46, 0.80, r));
    float band = exp(-pow(d.y / 0.115, 2.0));
    float halo_ring = exp(-pow((r - 0.245) / 0.105, 2.0));
    float flow_weight = clamp(disk_env * (band * 0.95 + halo_ring * 0.85), 0.0, 1.0);

    float cycle = 0.34;
    float p0 = fract(t * cycle);
    float p1 = fract(t * cycle + 0.5);
    float blend = abs(2.0 * p0 - 1.0);

    float swirl_spd = 0.42 / pow(max(r, 0.12), 0.75);
    vec2 tang = r > 0.01 ? vec2(-pa.y, pa.x) / r : vec2(0.0);
    // Smooth odd equatorial shear with zero cut/seam across the midline
    float smooth_y = d.y / (abs(d.y) + 0.055);
    vec2 shear = vec2(-smooth_y * 0.14 * band + tang.x, tang.y * 0.72);
    vec2 flow = vec2(shear.x / (16.0 / 9.0), shear.y) * flow_weight * swirl_spd * 0.068;

    vec2 uv0 = clamp(base_uv + flow * (p0 - 0.5), 0.001, 0.999);
    vec2 uv1 = clamp(base_uv + flow * (p1 - 0.5), 0.001, 0.999);
    vec3 col = mix(texture(u_tex, uv0).rgb, texture(u_tex, uv1).rgb, blend);

    // Relativistic flowing plasma luminosity sweep driven by actual photo filaments
    float luma = dot(col, vec3(0.299, 0.587, 0.114));
    float streak_n = fbm(vec2(ang * 2.5 - t * 0.95, r * 18.0 + t * 0.12));
    float disk_n = fbm(vec2(d.x * 7.5 - t * 1.15, d.y * 28.0));
    float mod_glow = mix(streak_n, disk_n, band * 0.65);
    col += col * (mod_glow - 0.42) * flow_weight * 0.95;

    float doppler = 0.5 + 0.5 * sin(ang - t * 0.72);
    col += vec3(0.45, 0.72, 1.0) * smoothstep(0.10, 0.68, luma) * flow_weight * (0.08 + 0.18 * doppler);

    // Modulate the actual warm reddish inner ring already present in the photo
    float warmth = clamp((col.r - col.b) * 3.0, 0.0, 1.0);
    float pulse = 0.75 + 0.25 * sin(t * 2.1 + ang * 2.0);
    col += vec3(1.0, 0.52, 0.30) * warmth * luma * 0.38 * pulse;
    col += click_glow * vec3(0.62, 0.84, 1.0);
    return col;
}

// MODE 2: Tierra azul — TRUE 3D ray-sphere rotating NASA Earth with drifting clouds & atmosphere
vec3 render_blue_earth(vec2 suv, float aspect) {
    float t = u_time;
    vec2 click_off;
    vec3 click_glow = click_lensing(suv, aspect, click_off);
    vec2 p = suv + click_off;

    vec3 bg = starfield(p, aspect, t);

    vec2 center = vec2(0.50, 0.50) + u_mouse * 0.012;
    vec2 d = vec2((p.x - center.x) * aspect, -(p.y - center.y));
    float radius = 0.355;
    float r = length(d) / radius;

    // Outer Rayleigh blue atmospheric glow halo around the planet
    float halo = exp(-max(r - 0.96, 0.0) * 6.2) * smoothstep(0.75, 1.02, r);
    vec3 atmo_col = vec3(0.22, 0.60, 1.0);
    bg += atmo_col * halo * (0.52 + 0.08 * sin(t * 0.9));

    if (r < 1.0) {
        float z = sqrt(max(0.0, 1.0 - r * r));
        vec3 n = normalize(vec3(d.x / radius, d.y / radius, z));

        // Axial tilt (~18 deg) so polar caps & continents sweep gracefully
        float tilt = 0.31;
        float ct = cos(tilt), st = sin(tilt);
        vec3 nr = vec3(n.x, n.y * ct - n.z * st, n.y * st + n.z * ct);

        // Noticeable smooth continuous prograde rotation (West -> East)
        float lon = atan(nr.x, nr.z);
        float lat = asin(clamp(nr.y, -1.0, 1.0));
        float u_day = fract((lon / TAU) + 0.22 - t * 0.042);
        float v_day = clamp(0.5 - lat / PI, 0.002, 0.998);
        vec3 earth_rgb = texture(u_tex, vec2(u_day, v_day)).rgb;

        // Independently rotating NASA satellite cloud deck
        float u_cld = fract((lon / TAU) + 0.22 - t * 0.062);
        float u_cld_shd = fract(u_cld - 0.008);
        float cloud = texture(u_clouds, vec2(u_cld, v_day)).r;
        float cloud_shd = texture(u_clouds, vec2(u_cld_shd, v_day)).r;

        // Cast subtle cloud shadow onto continents & oceans
        earth_rgb *= (1.0 - 0.34 * cloud_shd);
        vec3 lit_cloud = vec3(0.96, 0.98, 1.0);

        // Directional sunlit hemisphere + deep cobalt twilight rim
        vec3 sun = normalize(vec3(0.62, 0.28, 0.73));
        float ndl = dot(n, sun);
        float day_light = smoothstep(-0.18, 0.65, ndl);
        float diff = 0.14 + 0.94 * max(ndl, 0.0);

        // Ocean specular glint on water pixels
        float ocean_mask = smoothstep(0.02, 0.18, earth_rgb.b - max(earth_rgb.r, earth_rgb.g * 0.85));
        vec3 h = normalize(sun + vec3(0.0, 0.0, 1.0));
        float spec = pow(max(dot(n, h), 0.0), 38.0) * ocean_mask * (1.0 - cloud * 0.85) * max(ndl, 0.0);

        // Composite surface + clouds + terminator + Fresnel Rayleigh limb
        vec3 surf = earth_rgb * diff + vec3(0.65, 0.82, 1.0) * spec * 0.55;
        vec3 cld_col = lit_cloud * (0.12 + 0.96 * max(ndl, 0.0));
        vec3 planet = mix(surf, cld_col, clamp(cloud * 1.15, 0.0, 0.95));
        float term = exp(-pow((ndl + 0.02) / 0.16, 2.0)) * 0.10;
        planet += vec3(0.18, 0.36, 0.85) * term * day_light;

        float fresnel = pow(1.0 - max(n.z, 0.0), 2.8);
        planet += vec3(0.28, 0.70, 1.0) * fresnel * (0.45 + 0.55 * max(ndl, 0.05));
        float edge = smoothstep(1.0, 0.985, r);
        bg = mix(bg, planet, edge);
    }

    bg += click_glow * vec3(0.32, 0.80, 1.0);
    return bg;
}

// MODE 3: Estrella fugaz — rolling sunset clouds + shimmering sky + blazing meteors that light clouds
vec3 render_sunset_meteor(vec2 suv, float aspect) {
    float t = u_time;
    float zoom = 1.04 + 0.01 * sin(t * 0.19);
    vec2 pan = u_mouse * 0.014;
    vec2 click_off;
    vec3 click_glow = click_lensing(suv, aspect, click_off);
    vec2 base_uv = cover_uv(suv + click_off, u_res, u_tex_size, zoom, pan);

    // Lower cloud sea smoothly glides horizontally in two-phase layered advection
    float cloud_mask = smoothstep(0.58, 0.74, base_uv.y);
    float depth = clamp((base_uv.y - 0.60) / 0.40, 0.0, 1.0);
    float spd = 0.085 + 0.18 * depth;
    float p0 = fract(t * 0.28);
    float p1 = fract(t * 0.28 + 0.5);
    float w = abs(2.0 * p0 - 1.0);
    vec2 drift = vec2(-spd, 0.014 * sin(t * 0.45 + base_uv.x * 6.0));
    vec2 c_uv0 = clamp(base_uv + drift * (p0 - 0.5) * cloud_mask, 0.001, 0.999);
    vec2 c_uv1 = clamp(base_uv + drift * (p1 - 0.5) * cloud_mask, 0.001, 0.999);
    vec3 cloud_col = mix(texture(u_tex, c_uv0).rgb, texture(u_tex, c_uv1).rgb, w);

    vec3 sky_col = texture(u_tex, base_uv).rgb;
    vec3 col = mix(sky_col, cloud_col, cloud_mask);

    // Animated warm golden-violet horizon pulse + drifting light bands across clouds
    float horiz = exp(-pow((base_uv.y - 0.66) / 0.11, 2.0));
    float shimmer = 0.75 + 0.25 * fbm(vec2(base_uv.x * 4.5 - t * 0.35, base_uv.y * 6.0));
    col += vec3(0.95, 0.50, 0.24) * horiz * (shimmer - 0.52) * 0.20;

    // Animated shooting stars in upper sky + warm bounce lighting onto cloud tops
    float sky_mask = 1.0 - smoothstep(0.54, 0.66, base_uv.y);
    float cloud_top = exp(-pow((base_uv.y - 0.72) / 0.12, 2.0));
    for (int i = 0; i < 3; i++) {
        float cyc = 4.2 + float(i) * 1.9;
        float lt = mod(t + float(i) * 2.15, cyc);
        float dur = 0.95;
        if (lt < dur) {
            float u = lt / dur;
            float fade = sin(u * PI);
            vec2 s_pos = vec2(0.82 - float(i) * 0.19, 0.10 + float(i) * 0.08);
            vec2 dir = normalize(vec2(-0.84, 0.52));
            vec2 head = s_pos + dir * (0.48 * u);
            vec2 rel = vec2((base_uv.x - head.x) * aspect, base_uv.y - head.y);
            vec2 dira = normalize(vec2(dir.x * aspect, dir.y));
            float proj = dot(rel, dira);
            float perp = abs(rel.x * dira.y - rel.y * dira.x);
            float tail_len = 0.24;
            if (proj <= 0.01 && proj >= -tail_len) {
                float along = 1.0 + proj / tail_len;
                float streak = exp(-perp * 420.0) * pow(along, 2.1) * fade;
                vec3 mcol = i == 1 ? vec3(0.86, 0.88, 1.0) : vec3(1.0, 0.86, 0.62);
                col += mcol * streak * sky_mask * 1.35;
            }
            float hglow = exp(-length(rel) * 26.0) * fade;
            col += vec3(1.0, 0.94, 0.86) * hglow * sky_mask * 0.65;
            float bounce_x = exp(-pow((base_uv.x - head.x) / 0.20, 2.0));
            col += vec3(1.0, 0.72, 0.44) * bounce_x * cloud_top * fade * 0.14;
        }
    }

    // Gentle pinprick twinkling stars above cloud line
    vec2 sg = base_uv * vec2(aspect * 76.0, 76.0);
    vec2 sid = floor(sg);
    float sh = hash12(sid + 41.3);
    if (sh > 0.972 && base_uv.y < 0.58) {
        vec2 gv = fract(sg) - 0.5;
        float tw = 0.45 + 0.55 * sin(t * (1.8 + sh * 4.0) + sh * 60.0);
        col += vec3(0.95, 0.96, 1.0) * smoothstep(0.11, 0.0, length(gv)) * tw * sky_mask * 0.65;
    }

    col += click_glow * vec3(1.0, 0.82, 0.62);
    return col;
}

// MODE 4: Singularidad monocroma — tilted swirling B&W accretion disk + pulsing lens flare + fixed astronaut
vec3 render_mono_singularity(vec2 suv, float aspect) {
    float t = u_time;
    float zoom = 1.04 + 0.012 * sin(t * 0.23);
    vec2 pan = u_mouse * 0.014;
    vec2 click_off;
    vec3 click_glow = click_lensing(suv, aspect, click_off);
    vec2 base_uv = cover_uv(suv + click_off, u_res, u_tex_size, zoom, pan);

    // Protect anonymous lone astronaut silhouette (bottom-right) from swirling warp
    vec2 astro_c = vec2(0.768, 0.840);
    vec2 ad = (base_uv - astro_c) / vec2(0.068, 0.165);
    float astro_mask = 1.0 - smoothstep(0.72, 1.25, length(ad));

    // Measured exact shadow center in assets/backgrounds/mono_singularity.jpg
    vec2 c = vec2(0.592, 0.394);
    vec2 d = base_uv - c;
    vec2 pa = vec2(d.x * (16.0 / 9.0), d.y);
    float r = length(pa);

    // Rotate frame by disk tilt (-19.5 deg = -0.34 rad)
    float ct = cos(0.34), st = sin(0.34);
    vec2 rot_p = vec2(pa.x * ct - pa.y * st, pa.x * st + pa.y * ct);
    float disk_band = exp(-pow(rot_p.y / 0.145, 2.0));
    float ring_band = exp(-pow((r - 0.34) / 0.15, 2.0));
    float flow_w = clamp((disk_band * 0.95 + ring_band * 0.85) * smoothstep(0.195, 0.245, r), 0.0, 1.0) * (1.0 - astro_mask);

    float p0 = fract(t * 0.30);
    float p1 = fract(t * 0.30 + 0.5);
    float blend = abs(2.0 * p0 - 1.0);
    vec2 tang = r > 0.01 ? vec2(-pa.y, pa.x) / r : vec2(0.0);
    vec2 flow = vec2(tang.x / (16.0 / 9.0), tang.y) * flow_w * (0.28 / pow(max(r, 0.20), 0.6)) * 0.072;

    // Gentle zero-G micro float on the astronaut silhouette
    vec2 astro_uv = clamp(base_uv + vec2(sin(t * 0.65) * 0.0022, cos(t * 0.8) * 0.0030) * astro_mask, 0.001, 0.999);
    vec2 uv0 = clamp(base_uv + flow * (p0 - 0.5), 0.001, 0.999);
    vec2 uv1 = clamp(base_uv + flow * (p1 - 0.5), 0.001, 0.999);
    vec3 disk_col = mix(texture(u_tex, uv0).rgb, texture(u_tex, uv1).rgb, blend);
    vec3 col = mix(disk_col, texture(u_tex, astro_uv).rgb, astro_mask);

    // Modulate luminous B&W gas directly along the real photo's bright filaments (no synthetic offset ring)
    float luma = dot(col, vec3(0.299, 0.587, 0.114));
    float ang = atan(rot_p.y, rot_p.x);
    float swirl_n = fbm(vec2(ang * 2.8 - t * 0.88, r * 14.0));
    col += col * (swirl_n - 0.44) * flow_w * 0.92;
    float pulse_ring = 0.5 + 0.5 * sin(t * 1.9 + ang * 3.0);
    col += vec3(0.95, 0.97, 1.0) * smoothstep(0.45, 0.92, luma) * flow_w * 0.10 * pulse_ring;

    // Pulsing & slowly rotating fierce white lens flare on right edge
    vec2 flare_c = vec2(0.840, 0.335);
    vec2 fd = vec2((base_uv.x - flare_c.x) * (16.0 / 9.0), base_uv.y - flare_c.y);
    float fdist = length(fd);
    float fp = 0.78 + 0.22 * sin(t * 2.3);
    float anam = exp(-abs(fd.y + fd.x * 0.35) * 42.0) * exp(-fdist * 2.2) * fp;
    float rays = pow(abs(cos(atan(fd.y, fd.x) * 3.0 + t * 0.35)), 12.0) * exp(-fdist * 4.0) * fp;
    col += vec3(0.94, 0.96, 1.0) * (anam * 0.22 + rays * 0.20 + exp(-fdist * 9.0) * 0.12 * fp);

    col += click_glow * vec3(0.92, 0.95, 1.0);
    return col;
}

// MODE 5: Nebulosa violeta — continuous dual-phase curl-flowing cosmic gas + protected ringed planet
vec3 render_violet_nebula(vec2 suv, float aspect) {
    float t = u_time;
    float zoom = 1.045 + 0.014 * sin(t * 0.21);
    vec2 pan = u_mouse * 0.016;
    vec2 click_off;
    vec3 click_glow = click_lensing(suv, aspect, click_off);
    vec2 base_uv = cover_uv(suv + click_off, u_res, u_tex_size, zoom, pan);

    // Measured exact ringed planet center in assets/backgrounds/violet_nebula.jpg
    vec2 pl_c = vec2(0.800, 0.315);
    vec2 pd = vec2((base_uv.x - pl_c.x) * (16.0 / 9.0), base_uv.y - pl_c.y);
    float pl_mask = 1.0 - smoothstep(0.070, 0.130, length(pd));

    // Smooth dual-phase curl-like billowing flow across the nebula gas clouds
    vec2 n_pos = base_uv * 3.2;
    float n1 = fbm(n_pos + vec2(t * 0.055, -t * 0.045));
    float n2 = fbm(n_pos + vec2(5.2 - t * 0.045, 1.3 + t * 0.055));
    vec2 flow = (vec2(n1, n2) - 0.5) * 0.095 * (1.0 - pl_mask);

    float p0 = fract(t * 0.26);
    float p1 = fract(t * 0.26 + 0.5);
    float w = abs(2.0 * p0 - 1.0);
    vec2 uv0 = clamp(base_uv + flow * (p0 - 0.5), 0.001, 0.999);
    vec2 uv1 = clamp(base_uv + flow * (p1 - 0.5), 0.001, 0.999);
    vec3 col = mix(texture(u_tex, uv0).rgb, texture(u_tex, uv1).rgb, w);

    // Out-of-phase volumetric emission shimmer between magenta & electric-blue lobes
    float luma = dot(col, vec3(0.299, 0.587, 0.114));
    float neb_mask = smoothstep(0.08, 0.65, luma) * (1.0 - pl_mask);
    float pulse_m = 0.5 + 0.5 * sin(t * 0.85 + base_uv.x * 4.0);
    float pulse_b = 0.5 + 0.5 * cos(t * 0.72 + base_uv.y * 5.0);
    float wisps = fbm(base_uv * 6.5 + vec2(t * 0.14, -t * 0.10)) - 0.45;
    col += vec3(0.72, 0.22, 0.88) * neb_mask * max(0.0, wisps) * (0.35 + 0.35 * pulse_m) * 0.50;
    col += vec3(0.20, 0.52, 1.00) * neb_mask * max(0.0, -wisps + 0.12) * (0.35 + 0.35 * pulse_b) * 0.48;

    col += click_glow * vec3(0.78, 0.46, 1.0);
    return col;
}

// MODE 7: Custom static PNG/JPG — clean aspect-cover with gentle pointer parallax + click ripple
vec3 render_custom(vec2 suv, float aspect) {
    float zoom = 1.035 + 0.01 * sin(u_time * 0.20);
    vec2 pan = u_mouse * 0.012;
    vec2 click_off;
    vec3 click_glow = click_lensing(suv, aspect, click_off);
    vec2 uv = cover_uv(suv + click_off, u_res, u_tex_size, zoom, pan);
    return texture(u_tex, uv).rgb + click_glow * vec3(0.45, 0.85, 0.82);
}

void main() {
    // Flip Y so screen_uv (0,0) = top-left matches egui clicks & top-down image bytes
    vec2 suv = vec2(v_uv.x, 1.0 - v_uv.y);
    float aspect = u_res.x / max(u_res.y, 1.0);

    vec3 col;
    if (u_mode == 1) {
        col = render_event_horizon(suv, aspect);
    } else if (u_mode == 2) {
        col = render_blue_earth(suv, aspect);
    } else if (u_mode == 3) {
        col = render_sunset_meteor(suv, aspect);
    } else if (u_mode == 4) {
        col = render_mono_singularity(suv, aspect);
    } else if (u_mode == 5) {
        col = render_violet_nebula(suv, aspect);
    } else {
        col = render_custom(suv, aspect);
    }

    // Apply protective dim veil identically to Color32::from_rgba_unmultiplied(6, 9, 15, alpha)
    vec3 veil = vec3(6.0 / 255.0, 9.0 / 255.0, 15.0 / 255.0);
    col = mix(clamp(col, 0.0, 1.0), veil, clamp(u_dim, 0.0, 0.88));
    frag_color = vec4(col, 1.0);
}
"#;

fn init_gl(gl: &glow::Context, state: &mut GlBgInner) -> Result<(), String> {
    let header = glsl_header(gl)?;
    let vert_src = format!("{header}{VERT_BODY}");
    let frag_src = format!("{header}{FRAG_BODY}");

    unsafe {
        let program = gl.create_program().map_err(|e| format!("create_program: {e}"))?;
        let vert = gl
            .create_shader(glow::VERTEX_SHADER)
            .map_err(|e| format!("create_shader vert: {e}"))?;
        gl.shader_source(vert, &vert_src);
        gl.compile_shader(vert);
        if !gl.get_shader_compile_status(vert) {
            let log = gl.get_shader_info_log(vert);
            gl.delete_shader(vert);
            gl.delete_program(program);
            return Err(format!("Vertex shader compile error: {log}"));
        }

        let frag = gl
            .create_shader(glow::FRAGMENT_SHADER)
            .map_err(|e| format!("create_shader frag: {e}"))?;
        gl.shader_source(frag, &frag_src);
        gl.compile_shader(frag);
        if !gl.get_shader_compile_status(frag) {
            let log = gl.get_shader_info_log(frag);
            gl.delete_shader(vert);
            gl.delete_shader(frag);
            gl.delete_program(program);
            return Err(format!("Fragment shader compile error: {log}"));
        }

        gl.attach_shader(program, vert);
        gl.attach_shader(program, frag);
        gl.bind_attrib_location(program, 0, "a_pos");
        gl.link_program(program);
        gl.delete_shader(vert);
        gl.delete_shader(frag);
        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(format!("Program link error: {log}"));
        }

        let vao = gl
            .create_vertex_array()
            .map_err(|e| format!("create_vertex_array: {e}"))?;
        let vbo = gl
            .create_buffer()
            .map_err(|e| format!("create_buffer: {e}"))?;

        let quad: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
        let bytes: &[u8] = std::slice::from_raw_parts(quad.as_ptr() as *const u8, quad.len() * 4);
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
        gl.bind_vertex_array(None);
        gl.bind_buffer(glow::ARRAY_BUFFER, None);

        let uniforms = UniformLocs {
            u_tex: gl.get_uniform_location(program, "u_tex"),
            u_clouds: gl.get_uniform_location(program, "u_clouds"),
            u_tex_size: gl.get_uniform_location(program, "u_tex_size"),
            u_res: gl.get_uniform_location(program, "u_res"),
            u_time: gl.get_uniform_location(program, "u_time"),
            u_mouse: gl.get_uniform_location(program, "u_mouse"),
            u_dim: gl.get_uniform_location(program, "u_dim"),
            u_mode: gl.get_uniform_location(program, "u_mode"),
            u_click_count: gl.get_uniform_location(program, "u_click_count"),
            u_clicks: [
                gl.get_uniform_location(program, "u_clicks[0]"),
                gl.get_uniform_location(program, "u_clicks[1]"),
                gl.get_uniform_location(program, "u_clicks[2]"),
                gl.get_uniform_location(program, "u_clicks[3]"),
            ],
        };

        state.program = Some(program);
        state.vao = Some(vao);
        state.vbo = Some(vbo);
        state.uniforms = Some(uniforms);
    }
    Ok(())
}

fn upload_jpeg_tex(gl: &glow::Context, bytes: &[u8], wrap_s_repeat: bool) -> Result<GpuTex, String> {
    let img = image::load_from_memory(bytes).map_err(|e| format!("decode image: {e}"))?;
    let rgba = img.to_rgba8();
    let w = rgba.width() as i32;
    let h = rgba.height() as i32;
    unsafe {
        let tex = gl.create_texture().map_err(|e| format!("create_texture: {e}"))?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        let ws = if wrap_s_repeat { glow::REPEAT } else { glow::CLAMP_TO_EDGE };
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, ws as i32);
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_T,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA as i32,
            w,
            h,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            Some(rgba.as_raw()),
        );
        gl.bind_texture(glow::TEXTURE_2D, None);
        Ok(GpuTex { tex, w, h })
    }
}

fn ensure_mode_textures(gl: &glow::Context, state: &mut GlBgInner, mode: i32) -> Result<(), String> {
    if mode == 2 {
        if !state.textures.contains_key(&2) {
            let tex = upload_jpeg_tex(gl, earth_equirect_bytes(), true)?;
            state.textures.insert(2, tex);
        }
        if state.clouds_tex.is_none() {
            state.clouds_tex = Some(upload_jpeg_tex(gl, earth_clouds_bytes(), true)?);
        }
        return Ok(());
    }

    if state.textures.contains_key(&mode) {
        return Ok(());
    }
    let kind = match mode {
        1 => BackgroundKind::AnimatedBlackHole,
        3 => BackgroundKind::AnimatedMeteorShower,
        4 => BackgroundKind::AnimatedMonoBlackHole,
        5 => BackgroundKind::AnimatedNebula,
        _ => return Ok(()),
    };
    let bytes = space_bg::preset_jpeg_bytes(kind)
        .ok_or_else(|| format!("No embedded bytes for mode {mode}"))?;
    let tex = upload_jpeg_tex(gl, bytes, false)?;
    state.textures.insert(mode, tex);
    Ok(())
}

fn draw_frame(
    gl: &glow::Context,
    state: &GlBgInner,
    info: &egui::PaintCallbackInfo,
    mode: i32,
    params: &ShaderDrawParams,
) {
    let (Some(program), Some(vao), Some(u)) = (&state.program, &state.vao, &state.uniforms) else {
        return;
    };
    let Some(main_tex) = state.textures.get(&mode) else {
        return;
    };
    let vp = info.viewport_in_pixels();

    unsafe {
        gl.use_program(Some(*program));
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(main_tex.tex));
        gl.uniform_1_i32(u.u_tex.as_ref(), 0);

        gl.active_texture(glow::TEXTURE1);
        let clouds_id = state.clouds_tex.as_ref().map(|c| c.tex).unwrap_or(main_tex.tex);
        gl.bind_texture(glow::TEXTURE_2D, Some(clouds_id));
        gl.uniform_1_i32(u.u_clouds.as_ref(), 1);

        gl.uniform_2_f32(u.u_tex_size.as_ref(), main_tex.w as f32, main_tex.h as f32);
        gl.uniform_2_f32(u.u_res.as_ref(), vp.width_px.max(1) as f32, vp.height_px.max(1) as f32);
        gl.uniform_1_f32(u.u_time.as_ref(), params.time);
        gl.uniform_2_f32(u.u_mouse.as_ref(), params.mouse_norm.x, params.mouse_norm.y);
        gl.uniform_1_f32(u.u_dim.as_ref(), params.dim_opacity);
        gl.uniform_1_i32(u.u_mode.as_ref(), mode);
        gl.uniform_1_i32(u.u_click_count.as_ref(), params.click_count.clamp(0, 4));
        for i in 0..4 {
            let ck = params.clicks[i];
            gl.uniform_4_f32(u.u_clicks[i].as_ref(), ck[0], ck[1], ck[2], ck[3]);
        }

        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
        gl.bind_vertex_array(Some(*vao));
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        gl.bind_vertex_array(None);
        gl.active_texture(glow::TEXTURE0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earth_equirect_and_clouds_decode_cleanly() {
        let eq = image::load_from_memory(earth_equirect_bytes()).expect("earth equirect decodes");
        assert_eq!(eq.width(), 1280);
        assert_eq!(eq.height(), 640);
        let cl = image::load_from_memory(earth_clouds_bytes()).expect("earth clouds decodes");
        assert_eq!(cl.width(), 1024);
        assert_eq!(cl.height(), 512);
    }

    #[test]
    fn shader_mode_mapping_handles_legacy_variants() {
        assert_eq!(shader_mode_for_kind(BackgroundKind::AnimatedBlackHole), 1);
        assert_eq!(shader_mode_for_kind(BackgroundKind::AnimatedBlueEarth), 2);
        assert_eq!(shader_mode_for_kind(BackgroundKind::AnimatedAurora), 2);
        assert_eq!(shader_mode_for_kind(BackgroundKind::AnimatedMeteorShower), 3);
        assert_eq!(shader_mode_for_kind(BackgroundKind::AnimatedMonoBlackHole), 4);
        assert_eq!(shader_mode_for_kind(BackgroundKind::AnimatedSaturn), 4);
        assert_eq!(shader_mode_for_kind(BackgroundKind::AnimatedNebula), 5);
        assert_eq!(shader_mode_for_kind(BackgroundKind::None), 0);
    }
}
