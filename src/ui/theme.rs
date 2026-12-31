use eframe::egui::{self, Color32};

use crate::types::ThemeMode;

#[derive(Clone, Copy)]
pub struct Palette {
    pub is_light: bool,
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

    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = if self.is_light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.panel_fill = self.bg_canvas;
        visuals.window_fill = self.bg_surface;
        visuals.extreme_bg_color = self.bg_sidebar;
        visuals.widgets.inactive.bg_fill = self.bg_elevated;
        visuals.widgets.hovered.bg_fill = if self.is_light {
            Color32::from_rgb(228, 233, 242)
        } else {
            Color32::from_rgb(36, 42, 54)
        };
        visuals.widgets.noninteractive.fg_stroke.color = self.text_primary;
        visuals.selection.bg_fill = Color32::from_rgb(38, 110, 175);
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
}
