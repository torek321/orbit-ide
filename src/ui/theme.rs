use eframe::egui::{self, Color32};

use crate::types::{BackgroundKind, CustomBackgroundConfig, ThemeMode};

#[derive(Clone, Copy)]
pub struct Palette {
    pub is_light: bool,
    pub has_custom_bg: bool,
    pub bg_canvas: Color32,
    pub bg_sidebar: Color32,
    pub bg_surface: Color32,
    pub bg_elevated: Color32,
    pub bg_user_msg: Color32,
    pub border: Color32,
    pub border_active: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub green: Color32,
    pub green_bg: Color32,
    pub green_border: Color32,
    pub red: Color32,
    pub amber: Color32,
    pub purple: Color32,
}

impl Palette {
    pub fn for_mode(mode: ThemeMode, system_prefers_light: bool) -> Self {
        let effective = match mode {
            ThemeMode::System => {
                if system_prefers_light {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
                }
            }
            other => other,
        };

        match effective {
            ThemeMode::Light => Self {
                is_light: true,
                has_custom_bg: false,
                bg_canvas: Color32::from_rgb(248, 249, 252),
                bg_sidebar: Color32::from_rgb(240, 242, 247),
                bg_surface: Color32::from_rgb(255, 255, 255),
                bg_elevated: Color32::from_rgb(238, 241, 246),
                bg_user_msg: Color32::from_rgb(228, 237, 250),
                border: Color32::from_rgb(207, 214, 228),
                border_active: Color32::from_rgb(38, 104, 184),
                text_primary: Color32::from_rgb(24, 28, 36),
                text_muted: Color32::from_rgb(82, 91, 110),
                accent: Color32::from_rgb(18, 104, 168),
                green: Color32::from_rgb(21, 122, 66),
                green_bg: Color32::from_rgb(222, 245, 232),
                green_border: Color32::from_rgb(44, 152, 92),
                red: Color32::from_rgb(184, 46, 46),
                amber: Color32::from_rgb(148, 95, 8),
                purple: Color32::from_rgb(108, 62, 168),
            },
            ThemeMode::Classic => Self {
                is_light: false,
                has_custom_bg: false,
                bg_canvas: Color32::from_rgb(17, 20, 26),
                bg_sidebar: Color32::from_rgb(14, 17, 22),
                bg_surface: Color32::from_rgb(22, 26, 34),
                bg_elevated: Color32::from_rgb(28, 33, 44),
                bg_user_msg: Color32::from_rgb(31, 48, 69),
                border: Color32::from_rgb(48, 56, 72),
                border_active: Color32::from_rgb(80, 145, 215),
                text_primary: Color32::from_rgb(232, 232, 232),
                text_muted: Color32::from_rgb(158, 166, 181),
                accent: Color32::from_rgb(96, 200, 255),
                green: Color32::from_rgb(85, 212, 135),
                green_bg: Color32::from_rgb(18, 48, 34),
                green_border: Color32::from_rgb(54, 156, 94),
                red: Color32::from_rgb(240, 117, 107),
                amber: Color32::from_rgb(245, 195, 90),
                purple: Color32::from_rgb(192, 154, 248),
            },
            ThemeMode::Dark | ThemeMode::System => Self {
                is_light: false,
                has_custom_bg: false,
                bg_canvas: Color32::from_rgb(13, 15, 20),
                bg_sidebar: Color32::from_rgb(11, 13, 17),
                bg_surface: Color32::from_rgb(19, 22, 28),
                bg_elevated: Color32::from_rgb(25, 29, 37),
                bg_user_msg: Color32::from_rgb(28, 34, 46),
                border: Color32::from_rgb(40, 46, 58),
                border_active: Color32::from_rgb(76, 155, 225),
                text_primary: Color32::from_rgb(232, 236, 242),
                text_muted: Color32::from_rgb(154, 163, 181),
                accent: Color32::from_rgb(76, 198, 224),
                green: Color32::from_rgb(72, 208, 128),
                green_bg: Color32::from_rgb(15, 44, 30),
                green_border: Color32::from_rgb(48, 150, 90),
                red: Color32::from_rgb(232, 110, 99),
                amber: Color32::from_rgb(242, 190, 86),
                purple: Color32::from_rgb(188, 152, 248),
            },
        }
    }

    pub fn adapt_for_background(
        mut self,
        bg: &CustomBackgroundConfig,
        avg_luma: Option<f32>,
    ) -> Self {
        if bg.kind == BackgroundKind::None {
            return self;
        }
        self.has_custom_bg = true;
        self.bg_canvas = Color32::TRANSPARENT;

        let sidebar_a = (bg.sidebar_opacity.clamp(0.18, 1.0) * 255.0).round() as u8;
        let card_a = (bg.card_opacity.clamp(0.28, 1.0) * 255.0).round() as u8;

        let bg_is_light = if bg.auto_text_color {
            avg_luma.map(|l| l > 0.52).unwrap_or(self.is_light)
        } else {
            self.is_light
        };

        if bg.auto_text_color {
            if bg_is_light {
                self.is_light = true;
                self.text_primary = Color32::from_rgb(18, 22, 30);
                self.text_muted = Color32::from_rgb(56, 65, 82);
                self.accent = Color32::from_rgb(14, 96, 158);
                self.green = Color32::from_rgb(18, 116, 60);
                self.green_border = Color32::from_rgb(38, 142, 84);
                self.green_bg = Color32::from_rgba_unmultiplied(216, 246, 228, card_a.max(195));
                self.bg_sidebar = Color32::from_rgba_unmultiplied(244, 246, 250, sidebar_a);
                self.bg_surface = Color32::from_rgba_unmultiplied(252, 253, 255, card_a);
                self.bg_elevated = Color32::from_rgba_unmultiplied(236, 240, 247, card_a);
                self.bg_user_msg = Color32::from_rgba_unmultiplied(222, 234, 250, card_a.max(180));
                self.border = Color32::from_rgba_unmultiplied(150, 162, 184, 150);
            } else {
                self.is_light = false;
                self.text_primary = Color32::from_rgb(242, 246, 252);
                self.text_muted = Color32::from_rgb(190, 200, 218);
                self.accent = Color32::from_rgb(92, 214, 238);
                self.green = Color32::from_rgb(80, 220, 140);
                self.green_border = Color32::from_rgb(56, 168, 102);
                self.green_bg = Color32::from_rgba_unmultiplied(16, 52, 34, card_a.max(170));
                self.bg_sidebar = Color32::from_rgba_unmultiplied(10, 13, 19, sidebar_a);
                self.bg_surface = Color32::from_rgba_unmultiplied(17, 21, 29, card_a);
                self.bg_elevated = Color32::from_rgba_unmultiplied(26, 31, 43, card_a);
                self.bg_user_msg = Color32::from_rgba_unmultiplied(28, 38, 56, card_a.max(175));
                self.border = Color32::from_rgba_unmultiplied(120, 140, 175, 95);
            }
        } else {
            let s = self.bg_sidebar;
            let sf = self.bg_surface;
            let el = self.bg_elevated;
            let um = self.bg_user_msg;
            self.bg_sidebar = Color32::from_rgba_unmultiplied(s.r(), s.g(), s.b(), sidebar_a);
            self.bg_surface = Color32::from_rgba_unmultiplied(sf.r(), sf.g(), sf.b(), card_a);
            self.bg_elevated = Color32::from_rgba_unmultiplied(el.r(), el.g(), el.b(), card_a);
            self.bg_user_msg = Color32::from_rgba_unmultiplied(um.r(), um.g(), um.b(), card_a);
        }

        self
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = if self.is_light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.panel_fill = self.bg_canvas;
        visuals.window_fill = if self.has_custom_bg {
            Color32::from_rgba_unmultiplied(
                self.bg_surface.r(),
                self.bg_surface.g(),
                self.bg_surface.b(),
                240,
            )
        } else {
            self.bg_surface
        };
        visuals.extreme_bg_color = self.bg_sidebar;
        visuals.widgets.inactive.bg_fill = self.bg_elevated;
        visuals.widgets.hovered.bg_fill = if self.is_light {
            Color32::from_rgba_unmultiplied(222, 228, 240, 220)
        } else {
            Color32::from_rgba_unmultiplied(44, 52, 68, 220)
        };
        visuals.widgets.noninteractive.fg_stroke.color = self.text_primary;
        visuals.selection.bg_fill = Color32::from_rgb(38, 110, 175);
        visuals.override_text_color = Some(self.text_primary);
        ctx.set_visuals(visuals);
    }
}

pub fn detect_system_light_theme(ctx: &egui::Context) -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(output) = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            if text.contains("0x1") {
                return true;
            }
            if text.contains("0x0") {
                return false;
            }
        }
    }
    ctx.system_theme() == Some(egui::Theme::Light)
}

fn rel_lum(c: Color32) -> f64 {
    let ch = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
}

pub fn contrast_ratio(fg: Color32, bg: Color32) -> f64 {
    let l1 = rel_lum(fg);
    let l2 = rel_lum(bg);
    let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_themes_pass_wcag_aa_contrast() {
        for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::Classic] {
            let p = Palette::for_mode(mode, false);
            assert!(
                contrast_ratio(p.text_primary, p.bg_canvas) >= 4.5,
                "{:?} text_primary failed WCAG AA",
                mode
            );
            assert!(
                contrast_ratio(p.text_muted, p.bg_canvas) >= 4.5,
                "{:?} text_muted failed WCAG AA ({:.2})",
                mode,
                contrast_ratio(p.text_muted, p.bg_canvas)
            );
            assert!(
                contrast_ratio(p.accent, p.bg_surface) >= 4.5,
                "{:?} accent failed WCAG AA ({:.2})",
                mode,
                contrast_ratio(p.accent, p.bg_surface)
            );
        }
    }

    #[test]
    fn custom_background_adapts_text_and_sidebar_alpha() {
        let mut cfg = CustomBackgroundConfig::default();
        cfg.kind = BackgroundKind::CustomImage;
        cfg.sidebar_opacity = 0.60;
        cfg.auto_text_color = true;

        let base = Palette::for_mode(ThemeMode::Dark, false);
        let adapted_light = base.adapt_for_background(&cfg, Some(0.85));
        assert!(adapted_light.is_light);
        assert!(adapted_light.has_custom_bg);
        assert_eq!(adapted_light.bg_canvas, Color32::TRANSPARENT);
        assert!(adapted_light.bg_sidebar.a() < 200);
        assert!(adapted_light.text_primary.r() < 40);

        let adapted_dark = base.adapt_for_background(&cfg, Some(0.12));
        assert!(!adapted_dark.is_light);
        assert!(adapted_dark.bg_sidebar.a() < 200);
        assert!(adapted_dark.text_primary.r() > 220);
    }
}
