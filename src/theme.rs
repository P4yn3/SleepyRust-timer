use eframe::egui::{self, Color32, Stroke, Visuals};

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub panel: Color32,
    pub panel_hover: Color32,
    pub card_border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub danger: Color32,
    pub danger_hover: Color32,
    pub danger_soft: Color32,
    pub success: Color32,
    pub field_bg: Color32,
    pub field_border: Color32,
    pub track: Color32,
    pub separator: Color32,
    pub menu_bg: Color32,
    pub menu_hover: Color32,
    pub disabled_text: Color32,
    pub disabled_bg: Color32,
    pub scrollbar: Color32,
    pub white: Color32,
}

fn c(hex: u32) -> Color32 {
    Color32::from_rgb(((hex >> 16) & 0xFF) as u8, ((hex >> 8) & 0xFF) as u8, (hex & 0xFF) as u8)
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            dark: true,
            bg: c(0x11151C),
            panel: c(0x1B222C),
            panel_hover: c(0x232C39),
            card_border: c(0x2C3644),
            text: c(0xE9EEF6),
            text_muted: c(0x9CA9BA),
            text_faint: c(0x6E7C90),
            accent: c(0x3B82F6),
            accent_hover: c(0x5B9BF8),
            accent_soft: c(0x17294A),
            danger: c(0xEF4444),
            danger_hover: c(0xF86A6A),
            danger_soft: c(0x3B1B1F),
            success: c(0x34D399),
            field_bg: c(0x141A22),
            field_border: c(0x364252),
            track: c(0x28323F),
            separator: c(0x26303D),
            menu_bg: c(0x1D2530),
            menu_hover: c(0x2A3546),
            disabled_text: c(0x5F6D7F),
            disabled_bg: c(0x1F2732),
            scrollbar: c(0x3D4A5C),
            white: Color32::WHITE,
        }
    } else {
        Palette {
            dark: false,
            bg: c(0xF4F6FA),
            panel: c(0xFFFFFF),
            panel_hover: c(0xF1F5FB),
            card_border: c(0xDCE3EC),
            text: c(0x17202F),
            text_muted: c(0x5C6879),
            text_faint: c(0x8B96A7),
            accent: c(0x2563EB),
            accent_hover: c(0x1D4ED8),
            accent_soft: c(0xE8F0FE),
            danger: c(0xDC2626),
            danger_hover: c(0xB91C1C),
            danger_soft: c(0xFDECEC),
            success: c(0x16A34A),
            field_bg: c(0xFFFFFF),
            field_border: c(0xCFD8E3),
            track: c(0xE3E8F0),
            separator: c(0xE4E9F0),
            menu_bg: c(0xFFFFFF),
            menu_hover: c(0xEEF3FA),
            disabled_text: c(0x9DA8B8),
            disabled_bg: c(0xEDF0F4),
            scrollbar: c(0xC3CCD9),
            white: Color32::WHITE,
        }
    }
}

/// Blends two colors (t = 0 -> a, t = 1 -> b).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), 255)
}

pub fn apply_visuals(ctx: &egui::Context, pal: &Palette) {
    let mut v = if pal.dark { Visuals::dark() } else { Visuals::light() };
    v.override_text_color = Some(pal.text);
    v.panel_fill = pal.bg;
    v.window_fill = pal.menu_bg;
    v.faint_bg_color = pal.panel;
    v.extreme_bg_color = pal.field_bg;
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 80);
    v.selection.stroke = Stroke::new(1.0_f32, pal.accent);
    v.hyperlink_color = pal.accent;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.card_border);
    v.widgets.inactive.bg_fill = pal.scrollbar;
    v.widgets.hovered.bg_fill = pal.text_faint;
    v.widgets.active.bg_fill = pal.accent;
    ctx.set_visuals(v);
}
