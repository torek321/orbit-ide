use std::f32::consts::TAU;
use std::fs;
use std::io::{Cursor, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, Stroke, TextureHandle, TextureOptions, Vec2};
use image::codecs::gif::GifDecoder;
use image::imageops::FilterType;
use image::{AnimationDecoder, DynamicImage};

use crate::types::{BackgroundKind, CustomBackgroundConfig};
use crate::ui::space_bg;

const MAX_BG_DIM: u32 = 1280;
const MAX_VIDEO_W: u32 = 960;
const MAX_GIF_FRAMES: usize = 120;

pub struct BgFrame {
    pub texture: TextureHandle,
    pub delay: Duration,
}

struct VideoFrame {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

struct ActiveVideo {
    rx: Receiver<Result<VideoFrame, String>>,
    stop: Arc<AtomicBool>,
    child_kill: Arc<AtomicBool>,
    texture: Option<TextureHandle>,
    last_upload: Instant,
    fps: f32,
    width: u32,
    height: u32,
}

impl ActiveVideo {
    fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.child_kill.store(true, Ordering::Relaxed);
    }
}

impl Drop for ActiveVideo {
    fn drop(&mut self) {
        self.stop();
    }
}

pub struct BackgroundEngine {
    loaded_path: String,
    frames: Vec<BgFrame>,
    current_frame: usize,
    last_frame_swap: Instant,
    started_at: Instant,
    video: Option<ActiveVideo>,
    pub avg_luminance: Option<f32>,
    pub load_error: Option<String>,
    pub is_animated_file: bool,
    pub is_video_file: bool,
}

impl Default for BackgroundEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl BackgroundEngine {
    pub fn new() -> Self {
        Self {
            loaded_path: String::new(),
            frames: Vec::new(),
            current_frame: 0,
            last_frame_swap: Instant::now(),
            started_at: Instant::now(),
            video: None,
            avg_luminance: None,
            load_error: None,
            is_animated_file: false,
            is_video_file: false,
        }
    }

    pub fn effective_luminance(&self, cfg: &CustomBackgroundConfig, base_is_light: bool) -> Option<f32> {
        let dim = cfg.dim_opacity.clamp(0.0, 0.90);
        let raw = match cfg.kind {
            BackgroundKind::None => return None,
            BackgroundKind::CustomImage => {
                self.avg_luminance.unwrap_or(if base_is_light { 0.80 } else { 0.14 })
            }
            BackgroundKind::AnimatedAurora => 0.11,
            BackgroundKind::AnimatedStarfield => 0.06,
            BackgroundKind::AnimatedGradient => 0.18,
            BackgroundKind::AnimatedBlackHole => 0.09,
            BackgroundKind::AnimatedSaturn => 0.11,
            BackgroundKind::AnimatedNebula => 0.13,
            BackgroundKind::AnimatedSolarSystem => 0.08,
            BackgroundKind::AnimatedMeteorShower => 0.07,
        };
        let eff = raw * (1.0 - dim) + 0.04 * dim;
        Some(eff.clamp(0.0, 1.0))
    }

    pub fn force_reload(&mut self) {
        if let Some(mut v) = self.video.take() {
            v.stop();
        }
        self.loaded_path.clear();
        self.frames.clear();
        self.current_frame = 0;
        self.avg_luminance = None;
        self.load_error = None;
        self.is_animated_file = false;
        self.is_video_file = false;
    }

    fn ensure_loaded(&mut self, ctx: &egui::Context, cfg: &CustomBackgroundConfig) {
        if cfg.kind != BackgroundKind::CustomImage {
            if let Some(mut v) = self.video.take() {
                v.stop();
            }
            return;
        }
        let target = cfg.path.trim().to_string();
        if target.is_empty() {
            self.force_reload();
            return;
        }
        if self.loaded_path == target
            && (!self.frames.is_empty() || self.video.is_some() || self.load_error.is_some())
        {
            return;
        }

        if let Some(mut v) = self.video.take() {
            v.stop();
        }
        self.loaded_path = target.clone();
        self.frames.clear();
        self.current_frame = 0;
        self.last_frame_swap = Instant::now();
        self.load_error = None;
        self.is_animated_file = false;
        self.is_video_file = false;

        if is_video_path(&target) {
            if !std::path::Path::new(&target).exists() {
                self.load_error = Some("No se encontró el archivo de video indicado.".to_string());
                return;
            }
            match start_video_decoder(&target) {
                Ok(active) => {
                    self.video = Some(active);
                    self.is_video_file = true;
                    self.is_animated_file = true;
                }
                Err(e) => {
                    self.load_error = Some(e);
                }
            }
            return;
        }

        let bytes = match fs::read(&target) {
            Ok(b) => b,
            Err(e) => {
                self.load_error = Some(format!("No se pudo abrir el fondo: {e}"));
                self.avg_luminance = None;
                return;
            }
        };

        let is_gif = target.to_lowercase().ends_with(".gif")
            || bytes.starts_with(b"GIF87a")
            || bytes.starts_with(b"GIF89a");

        if is_gif {
            match decode_gif_frames(ctx, &bytes) {
                Ok((frames, luma)) => {
                    self.is_animated_file = frames.len() > 1;
                    self.frames = frames;
                    self.avg_luminance = Some(luma);
                }
                Err(e) => {
                    self.load_error = Some(e);
                    self.avg_luminance = None;
                }
            }
        } else {
            match decode_static_image(ctx, &bytes) {
                Ok((frame, luma)) => {
                    self.frames = vec![frame];
                    self.avg_luminance = Some(luma);
                }
                Err(e) => {
                    self.load_error = Some(e);
                    self.avg_luminance = None;
                }
            }
        }
    }

    pub fn paint(
        &mut self,
        ctx: &egui::Context,
        cfg: &CustomBackgroundConfig,
        base_canvas: Color32,
    ) {
        if cfg.kind == BackgroundKind::None {
            if let Some(mut v) = self.video.take() {
                v.stop();
            }
            return;
        }

        self.ensure_loaded(ctx, cfg);

        let rect = ctx.screen_rect();
        // Paint directly onto LayerId::background() (the exact layer used by TopBottomPanel,
        // SidePanel, and CentralPanel) BEFORE any panel renders. Using a separate Order::Background
        // LayerId causes egui's GraphicLayers::drain() to draw it ON TOP of every panel.
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.rect_filled(rect, 0.0, base_canvas);

        let t = if cfg.animation_enabled {
            self.started_at.elapsed().as_secs_f32() * cfg.animation_speed.clamp(0.1, 3.0)
        } else {
            0.0
        };

        match cfg.kind {
            BackgroundKind::None => {}
            BackgroundKind::CustomImage => {
                if let Some(active) = self.video.as_mut() {
                    let speed = cfg.animation_speed.clamp(0.2, 2.5);
                    let frame_interval = Duration::from_secs_f32((1.0 / (active.fps * speed)).max(0.02));
                    let should_pull = active.texture.is_none()
                        || (cfg.animation_enabled && active.last_upload.elapsed() >= frame_interval);
                    if should_pull {
                        if let Ok(res) = active.rx.try_recv() {
                            match res {
                                Ok(vf) => {
                                    if self.avg_luminance.is_none() {
                                        self.avg_luminance =
                                            Some(sample_luminance(&vf.rgba, vf.width, vf.height));
                                    }
                                    let ci = ColorImage::from_rgba_unmultiplied(
                                        [vf.width, vf.height],
                                        &vf.rgba,
                                    );
                                    if let Some(tex) = active.texture.as_mut() {
                                        tex.set(ci, TextureOptions::LINEAR);
                                    } else {
                                        active.texture = Some(ctx.load_texture(
                                            "orbit_bg_video",
                                            ci,
                                            TextureOptions::LINEAR,
                                        ));
                                    }
                                    active.last_upload = Instant::now();
                                }
                                Err(err) => {
                                    self.load_error = Some(err);
                                }
                            }
                        }
                    }
                    if let Some(tex) = active.texture.as_ref() {
                        let uv = compute_cover_uv(rect.size(), tex.size_vec2());
                        painter.image(tex.id(), rect, uv, Color32::WHITE);
                    }
                    if cfg.animation_enabled {
                        ctx.request_repaint_after(frame_interval);
                    }
                } else if !self.frames.is_empty() {
                    if self.frames.len() > 1 && cfg.animation_enabled {
                        let base_delay = self.frames[self.current_frame].delay;
                        let speed = cfg.animation_speed.clamp(0.2, 3.0);
                        let eff_delay = Duration::from_secs_f32(
                            (base_delay.as_secs_f32() / speed).max(0.025),
                        );
                        if self.last_frame_swap.elapsed() >= eff_delay {
                            self.current_frame = (self.current_frame + 1) % self.frames.len();
                            self.last_frame_swap = Instant::now();
                        }
                        ctx.request_repaint_after(eff_delay);
                    }
                    let tex = &self.frames[self.current_frame].texture;
                    let uv = compute_cover_uv(rect.size(), tex.size_vec2());
                    painter.image(tex.id(), rect, uv, Color32::WHITE);
                }
            }
            BackgroundKind::AnimatedAurora => {
                paint_aurora(&painter, rect, t);
                if cfg.animation_enabled {
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
            }
            BackgroundKind::AnimatedStarfield => {
                paint_starfield(&painter, rect, t);
                if cfg.animation_enabled {
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
            }
            BackgroundKind::AnimatedBlackHole => {
                space_bg::paint_black_hole(&painter, rect, t);
                if cfg.animation_enabled {
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
            }
            BackgroundKind::AnimatedSaturn => {
                space_bg::paint_saturn(&painter, rect, t);
                if cfg.animation_enabled {
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
            }
            BackgroundKind::AnimatedNebula => {
                space_bg::paint_nebula(&painter, rect, t);
                if cfg.animation_enabled {
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
            }
            BackgroundKind::AnimatedSolarSystem => {
                space_bg::paint_solar_system(&painter, rect, t);
                if cfg.animation_enabled {
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
            }
            BackgroundKind::AnimatedMeteorShower => {
                space_bg::paint_meteor_shower(&painter, rect, t);
                if cfg.animation_enabled {
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
            }
            BackgroundKind::AnimatedGradient => {
                paint_animated_gradient(&painter, rect, t);
                if cfg.animation_enabled {
                    ctx.request_repaint_after(Duration::from_millis(40));
                }
            }
        }

        let alpha = (cfg.dim_opacity.clamp(0.0, 0.88) * 255.0).round() as u8;
        if alpha > 0 {
            painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(6, 9, 15, alpha));
        }
    }

    pub fn status_label(&self, cfg: &CustomBackgroundConfig) -> String {
        if let Some(err) = &self.load_error {
            return err.clone();
        }
        match cfg.kind {
            BackgroundKind::None => "Sin fondo personalizado".to_string(),
            BackgroundKind::AnimatedAurora => "Fondo animado: Aurora (mallas suaves en Rust)".to_string(),
            BackgroundKind::AnimatedStarfield => "Fondo animado: Órbita estelar".to_string(),
            BackgroundKind::AnimatedBlackHole => "Fondo animado: Agujero negro (disco de acreción)".to_string(),
            BackgroundKind::AnimatedSaturn => "Fondo animado: Saturno y anillos (Titán en órbita)".to_string(),
            BackgroundKind::AnimatedNebula => "Fondo animado: Nebulosa cósmica".to_string(),
            BackgroundKind::AnimatedSolarSystem => "Fondo animado: Sistema solar en órbita".to_string(),
            BackgroundKind::AnimatedMeteorShower => "Fondo animado: Lluvia de meteoros y Vía Láctea".to_string(),
            BackgroundKind::AnimatedGradient => "Fondo animado: Gradiente vivo".to_string(),
            BackgroundKind::CustomImage => {
                if let Some(v) = &self.video {
                    format!("Video MP4 en reproducción ({}×{} · {:.0} fps en bucle)", v.width, v.height, v.fps)
                } else if self.frames.is_empty() {
                    "Arrastra una imagen, GIF o MP4 o ingresa una ruta".to_string()
                } else if self.is_animated_file {
                    format!("GIF animado cargado ({} cuadros)", self.frames.len())
                } else {
                    "Imagen estática cargada".to_string()
                }
            }
        }
    }
}

pub fn is_video_path(path: &str) -> bool {
    let lower = path.trim().to_lowercase();
    lower.ends_with(".mp4")
        || lower.ends_with(".webm")
        || lower.ends_with(".mov")
        || lower.ends_with(".mkv")
}

fn find_ffmpeg_bin() -> Option<String> {
    let candidates = {
        #[cfg(target_os = "windows")]
        {
            let mut list = vec!["ffmpeg.exe".to_string(), "ffmpeg".to_string()];
            if let Ok(la) = std::env::var("LOCALAPPDATA") {
                list.push(format!("{la}\\Microsoft\\WinGet\\Links\\ffmpeg.exe"));
            }
            list.push(r"C:\ffmpeg\bin\ffmpeg.exe".to_string());
            list
        }
        #[cfg(not(target_os = "windows"))]
        {
            vec!["ffmpeg".to_string(), "/usr/bin/ffmpeg".to_string(), "/usr/local/bin/ffmpeg".to_string()]
        }
    };

    for cand in candidates {
        let mut cmd = Command::new(&cand);
        cmd.arg("-version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        if cmd.status().map(|s| s.success()).unwrap_or(false) {
            return Some(cand);
        }
    }
    None
}

pub fn compute_scaled_video_dims(src_w: u32, src_h: u32, max_w: u32) -> (u32, u32) {
    let sw = src_w.max(2);
    let sh = src_h.max(2);
    let (mut w, mut h) = if sw > max_w {
        let ratio = max_w as f32 / sw as f32;
        (max_w, ((sh as f32) * ratio).round().max(2.0) as u32)
    } else {
        (sw, sh)
    };
    if w % 2 == 1 {
        w += 1;
    }
    if h % 2 == 1 {
        h += 1;
    }
    (w, h)
}

pub fn parse_ffmpeg_resolution_and_fps(stderr: &str) -> (u32, u32, f32) {
    let mut width = 960u32;
    let mut height = 540u32;
    let mut fps = 24.0_f32;
    for line in stderr.lines() {
        if !line.contains("Video:") {
            continue;
        }
        for tok in line.split(|c: char| c == ',' || c == ' ') {
            if let Some((ws, hs)) = tok.split_once('x') {
                if let (Ok(w), Ok(h)) = (ws.parse::<u32>(), hs.parse::<u32>()) {
                    if (64..=8192).contains(&w) && (64..=8192).contains(&h) {
                        width = w;
                        height = h;
                    }
                }
            }
        }
        if let Some(pos) = line.find(" fps") {
            let prefix = line[..pos].trim_end();
            if let Some(num) = prefix.split(|c: char| c == ',' || c == ' ').last() {
                if let Ok(f) = num.parse::<f32>() {
                    if (1.0..=120.0).contains(&f) {
                        fps = f.min(24.0);
                    }
                }
            }
        }
        break;
    }
    (width, height, fps)
}

fn probe_video_info(ffmpeg: &str, path: &str) -> (u32, u32, f32) {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-i", path])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let Ok(out) = cmd.output() else {
        return (960, 540, 24.0);
    };
    let stderr = String::from_utf8_lossy(&out.stderr);
    parse_ffmpeg_resolution_and_fps(&stderr)
}

fn start_video_decoder(path: &str) -> Result<ActiveVideo, String> {
    let Some(ffmpeg) = find_ffmpeg_bin() else {
        return Err(
            "Para reproducir .mp4 instala ffmpeg (PowerShell: winget install Gyan.FFmpeg) y reinicia Orbit."
                .to_string(),
        );
    };

    let (src_w, src_h, fps) = probe_video_info(&ffmpeg, path);
    let (w, h) = compute_scaled_video_dims(src_w, src_h, MAX_VIDEO_W);
    let frame_bytes = (w as usize) * (h as usize) * 4;

    let (tx, rx) = mpsc::sync_channel::<Result<VideoFrame, String>>(2);
    let stop = Arc::new(AtomicBool::new(false));
    let child_kill = Arc::new(AtomicBool::new(false));
    let stop_t = stop.clone();
    let path_owned = path.to_string();

    thread::spawn(move || {
        let mut cmd = Command::new(&ffmpeg);
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-stream_loop",
            "-1",
            "-i",
            &path_owned,
            "-an",
            "-vf",
            &format!("scale={w}:{h},fps={fps:.0}"),
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }

        let mut child: Child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let _ = tx.send(Err(format!("Error iniciando decodificador MP4: {e}")));
                return;
            }
        };
        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = tx.send(Err("No se pudo abrir la salida de video MP4.".to_string()));
            return;
        };

        loop {
            if stop_t.load(Ordering::Relaxed) {
                break;
            }
            let mut buf = vec![0u8; frame_bytes];
            if stdout.read_exact(&mut buf).is_err() {
                break;
            }
            if stop_t.load(Ordering::Relaxed) {
                break;
            }
            if tx
                .send(Ok(VideoFrame {
                    width: w as usize,
                    height: h as usize,
                    rgba: buf,
                }))
                .is_err()
            {
                break;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
    });

    Ok(ActiveVideo {
        rx,
        stop,
        child_kill,
        texture: None,
        last_upload: Instant::now() - Duration::from_secs(1),
        fps,
        width: w,
        height: h,
    })
}

fn decode_static_image(ctx: &egui::Context, bytes: &[u8]) -> Result<(BgFrame, f32), String> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| format!("No se pudo decodificar la imagen: {e}"))?;
    let resized = downscale_if_needed(img);
    let rgba = resized.to_rgba8();
    let luma = sample_luminance(rgba.as_raw(), rgba.width() as usize, rgba.height() as usize);
    let ci = ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    );
    let texture = ctx.load_texture("orbit_bg_static", ci, TextureOptions::LINEAR);
    Ok((
        BgFrame {
            texture,
            delay: Duration::from_secs(1),
        },
        luma,
    ))
}

fn decode_gif_frames(ctx: &egui::Context, bytes: &[u8]) -> Result<(Vec<BgFrame>, f32), String> {
    let decoder = GifDecoder::new(Cursor::new(bytes))
        .map_err(|e| format!("Error abriendo GIF: {e}"))?;
    let raw_frames = decoder
        .into_frames()
        .collect_frames()
        .map_err(|e| format!("Error decodificando cuadros GIF: {e}"))?;
    if raw_frames.is_empty() {
        return Err("El GIF no contiene cuadros.".to_string());
    }

    let step = if raw_frames.len() > MAX_GIF_FRAMES {
        (raw_frames.len() as f32 / MAX_GIF_FRAMES as f32).ceil() as usize
    } else {
        1
    };

    let mut out = Vec::new();
    let mut luma_sum = 0.0_f32;
    let mut luma_cnt = 0usize;

    for (idx, frame) in raw_frames.into_iter().step_by(step).enumerate() {
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = if den == 0 {
            80
        } else {
            ((num as f32 / den as f32) * step as f32).round().max(25.0) as u64
        };
        let dyn_img = downscale_if_needed(DynamicImage::ImageRgba8(frame.into_buffer()));
        let rgba = dyn_img.to_rgba8();
        if idx < 5 {
            luma_sum += sample_luminance(rgba.as_raw(), rgba.width() as usize, rgba.height() as usize);
            luma_cnt += 1;
        }
        let ci = ColorImage::from_rgba_unmultiplied(
            [rgba.width() as usize, rgba.height() as usize],
            rgba.as_raw(),
        );
        let tex = ctx.load_texture(format!("orbit_bg_gif_{idx}"), ci, TextureOptions::LINEAR);
        out.push(BgFrame {
            texture: tex,
            delay: Duration::from_millis(ms),
        });
    }

    let avg_luma = if luma_cnt > 0 {
        luma_sum / luma_cnt as f32
    } else {
        0.2
    };
    Ok((out, avg_luma))
}

fn downscale_if_needed(img: DynamicImage) -> DynamicImage {
    if img.width() > MAX_BG_DIM {
        let ratio = MAX_BG_DIM as f32 / img.width() as f32;
        let new_h = ((img.height() as f32) * ratio).round().max(1.0) as u32;
        img.resize_exact(MAX_BG_DIM, new_h, FilterType::Triangle)
    } else {
        img
    }
}

pub fn sample_luminance(rgba: &[u8], width: usize, height: usize) -> f32 {
    let total_pixels = width * height;
    if total_pixels == 0 {
        return 0.15;
    }
    let stride = (total_pixels / 400).max(1);
    let mut sum = 0.0_f64;
    let mut count = 0usize;
    let mut i = 0usize;
    while i < total_pixels {
        let base = i * 4;
        if base + 2 < rgba.len() {
            let r = rgba[base] as f64 / 255.0;
            let g = rgba[base + 1] as f64 / 255.0;
            let b = rgba[base + 2] as f64 / 255.0;
            sum += 0.2126 * r + 0.7152 * g + 0.0722 * b;
            count += 1;
        }
        i += stride;
    }
    if count > 0 {
        (sum / count as f64) as f32
    } else {
        0.15
    }
}

fn compute_cover_uv(rect_size: Vec2, tex_size: Vec2) -> Rect {
    if rect_size.x <= 0.0 || rect_size.y <= 0.0 || tex_size.x <= 0.0 || tex_size.y <= 0.0 {
        return Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    }
    let rect_aspect = rect_size.x / rect_size.y;
    let tex_aspect = tex_size.x / tex_size.y;
    if rect_aspect > tex_aspect {
        let h = tex_aspect / rect_aspect;
        let pad = (1.0 - h) * 0.5;
        Rect::from_min_max(Pos2::new(0.0, pad), Pos2::new(1.0, 1.0 - pad))
    } else {
        let w = rect_aspect / tex_aspect;
        let pad = (1.0 - w) * 0.5;
        Rect::from_min_max(Pos2::new(pad, 0.0), Pos2::new(1.0 - pad, 1.0))
    }
}

pub(crate) fn paint_soft_glow_orb(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    rgb: (u8, u8, u8),
    peak_alpha: f32,
) {
    let segs = 40usize;
    let mut mesh = egui::Mesh::default();
    let white_uv = egui::pos2(0.0, 0.0);
    let c_alpha = (peak_alpha * 4.5).clamp(0.0, 120.0) as u8;
    if c_alpha == 0 {
        return;
    }
    mesh.vertices.push(egui::epaint::Vertex {
        pos: center,
        uv: white_uv,
        color: Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, c_alpha),
    });
    let rim_col = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, 0);
    for i in 0..=segs {
        let ang = (i as f32 / segs as f32) * TAU;
        mesh.vertices.push(egui::epaint::Vertex {
            pos: Pos2::new(center.x + radius * ang.cos(), center.y + radius * ang.sin()),
            uv: white_uv,
            color: rim_col,
        });
        if i > 0 {
            mesh.indices.extend_from_slice(&[0, i as u32, (i + 1) as u32]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_aurora_ribbon(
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
    let steps = 56usize;
    let mut mesh = egui::Mesh::default();
    let edge_col = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, 0);
    let mid_col = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, peak_alpha);
    let white_uv = egui::pos2(0.0, 0.0);

    for s in 0..=steps {
        let u = s as f32 / steps as f32;
        let x = rect.left() + u * rect.width();
        let wave = (u * TAU * freq + phase).sin() * amp * rect.height()
            + (u * TAU * (freq * 0.5) - phase * 0.65).cos() * (amp * 0.45) * rect.height();
        let y_mid = rect.top() + rect.height() * y_base + wave;
        let local_hh =
            half_height * rect.height() * (0.82 + 0.18 * (u * TAU * 0.9 + phase * 0.5).sin());

        mesh.vertices.push(egui::epaint::Vertex {
            pos: Pos2::new(x, y_mid - local_hh),
            uv: white_uv,
            color: edge_col,
        });
        mesh.vertices.push(egui::epaint::Vertex {
            pos: Pos2::new(x, y_mid),
            uv: white_uv,
            color: mid_col,
        });
        mesh.vertices.push(egui::epaint::Vertex {
            pos: Pos2::new(x, y_mid + local_hh),
            uv: white_uv,
            color: edge_col,
        });

        if s > 0 {
            let base = (s * 3) as u32;
            let prev = base - 3;
            mesh.indices
                .extend_from_slice(&[prev, base, prev + 1, prev + 1, base, base + 1]);
            mesh.indices
                .extend_from_slice(&[prev + 1, base + 1, prev + 2, prev + 2, base + 1, base + 2]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_aurora(painter: &egui::Painter, rect: Rect, t: f32) {
    painter.rect_filled(rect, 0.0, Color32::from_rgb(7, 11, 20));
    paint_aurora_ribbon(painter, rect, 0.30, 0.07, 0.18, 1.15, t * 0.45, (32, 208, 168), 64);
    paint_aurora_ribbon(painter, rect, 0.46, 0.085, 0.21, 0.95, t * 0.34 + 2.1, (54, 152, 242), 56);
    paint_aurora_ribbon(painter, rect, 0.62, 0.075, 0.19, 1.25, t * 0.39 + 4.3, (146, 92, 242), 48);

    let cx = rect.center().x + (t * 0.22).sin() * rect.width() * 0.24;
    let cy = rect.top() + rect.height() * 0.30 + (t * 0.18).cos() * rect.height() * 0.12;
    paint_soft_glow_orb(
        painter,
        Pos2::new(cx, cy),
        rect.height().max(rect.width()) * 0.30,
        (44, 198, 224),
        10.0,
    );
    let cx2 = rect.center().x - (t * 0.17).cos() * rect.width() * 0.22;
    let cy2 = rect.top() + rect.height() * 0.68 + (t * 0.15).sin() * rect.height() * 0.10;
    paint_soft_glow_orb(
        painter,
        Pos2::new(cx2, cy2),
        rect.height().max(rect.width()) * 0.28,
        (124, 88, 236),
        8.0,
    );
}

fn paint_starfield(painter: &egui::Painter, rect: Rect, t: f32) {
    painter.rect_filled(rect, 0.0, Color32::from_rgb(7, 9, 16));
    let center = rect.center();
    paint_soft_glow_orb(painter, center, rect.width().max(rect.height()) * 0.45, (42, 92, 192), 9.0);
    let max_r = rect.width().min(rect.height()) * 0.56;
    for ring in 1..=3 {
        let r = max_r * (ring as f32 * 0.28);
        painter.circle_stroke(
            center,
            r,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(90, 145, 220, 26)),
        );
    }
    for i in 0..95usize {
        let seed = i as f32;
        let speed = 0.012 + ((i % 7) as f32) * 0.004;
        let x_norm = ((seed * 0.618_034 + t * speed * 0.25) % 1.0 + 1.0) % 1.0;
        let y_norm = ((seed * 0.381_966 + (t * speed * 0.12).sin() * 0.015) % 1.0 + 1.0) % 1.0;
        let twinkle = 0.45 + 0.55 * (t * (1.2 + (i % 5) as f32 * 0.4) + seed).sin().abs();
        let size = 1.0 + (i % 3) as f32 * 0.7;
        let alpha = (twinkle * 175.0) as u8;
        let col = if i % 9 == 0 {
            Color32::from_rgba_unmultiplied(96, 210, 255, alpha)
        } else if i % 13 == 0 {
            Color32::from_rgba_unmultiplied(180, 145, 255, alpha)
        } else {
            Color32::from_rgba_unmultiplied(230, 238, 255, alpha)
        };
        painter.circle_filled(
            Pos2::new(rect.left() + x_norm * rect.width(), rect.top() + y_norm * rect.height()),
            size,
            col,
        );
    }
}

fn paint_animated_gradient(painter: &egui::Painter, rect: Rect, t: f32) {
    let shift_a = (t * 0.22).sin() * 0.5 + 0.5;
    let shift_b = (t * 0.17 + 1.7).cos() * 0.5 + 0.5;
    let base_r = (14.0 + shift_a * 24.0) as u8;
    let base_g = (18.0 + shift_b * 20.0) as u8;
    let base_b = (36.0 + (1.0 - shift_a) * 30.0) as u8;
    painter.rect_filled(rect, 0.0, Color32::from_rgb(base_r, base_g, base_b));

    let p1 = Pos2::new(
        rect.left() + rect.width() * (0.28 + 0.26 * (t * 0.31).sin()),
        rect.top() + rect.height() * (0.32 + 0.22 * (t * 0.23).cos()),
    );
    let p2 = Pos2::new(
        rect.left() + rect.width() * (0.72 - 0.24 * (t * 0.27).cos()),
        rect.top() + rect.height() * (0.68 - 0.22 * (t * 0.19).sin()),
    );
    let rad = rect.width().max(rect.height()) * 0.46;
    paint_soft_glow_orb(painter, p1, rad, (36, 186, 158), 14.0);
    paint_soft_glow_orb(painter, p2, rad, (128, 92, 236), 14.0);
}

#[cfg(target_os = "windows")]
pub fn browse_background_file() -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = "Add-Type -AssemblyName System.Windows.Forms; \
                  $f = New-Object System.Windows.Forms.OpenFileDialog; \
                  $f.Filter = 'Fondos (*.png;*.jpg;*.jpeg;*.gif;*.mp4;*.webm;*.mov;*.mkv)|*.png;*.jpg;*.jpeg;*.gif;*.mp4;*.webm;*.mov;*.mkv|Todos (*.*)|*.*'; \
                  if ($f.ShowDialog() -eq 'OK') { Write-Output $f.FileName }";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

#[cfg(not(target_os = "windows"))]
pub fn browse_background_file() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_luminance_distinguishes_dark_and_bright_images() {
        let dark = vec![10u8, 12, 18, 255, 14, 16, 20, 255];
        let bright = vec![240u8, 242, 245, 255, 250, 248, 244, 255];
        assert!(sample_luminance(&dark, 2, 1) < 0.15);
        assert!(sample_luminance(&bright, 2, 1) > 0.85);
    }

    #[test]
    fn detects_supported_video_extensions() {
        assert!(is_video_path("C:\\wallpapers\\space.mp4"));
        assert!(is_video_path("galaxy.MP4"));
        assert!(is_video_path("loop.webm"));
        assert!(is_video_path("nebula.mov"));
        assert!(!is_video_path("photo.png"));
        assert!(!is_video_path("anim.gif"));
    }

    #[test]
    fn scales_video_dims_preserving_aspect_and_even_size() {
        let (w, h) = compute_scaled_video_dims(1920, 1080, 960);
        assert_eq!((w, h), (960, 540));
        let (w2, h2) = compute_scaled_video_dims(1081, 607, 960);
        assert_eq!(w2 % 2, 0);
        assert_eq!(h2 % 2, 0);
    }

    #[test]
    fn parses_ffmpeg_stream_metadata() {
        let sample = "  Stream #0:0(und): Video: h264 (High), yuv420p, 1920x1080 [SAR 1:1], 30 fps, 30 tbr";
        let (w, h, fps) = parse_ffmpeg_resolution_and_fps(sample);
        assert_eq!((w, h), (1920, 1080));
        assert_eq!(fps, 24.0);
    }
}
