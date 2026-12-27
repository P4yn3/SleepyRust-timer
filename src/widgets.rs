//! Custom painted widgets and drawing helpers.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Painter, Pos2, Rect, Response, Sense,
    Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::theme::{self, Palette};

pub mod fonts {
    use super::*;
    pub fn regular(size: f32) -> FontId {
        FontId::new(size, FontFamily::Proportional)
    }
    pub fn bold(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name("bold".into()))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Power,
    Moon,
    Monitor,
    Sun,
    Check,
    ChevronRight,
    ChevronLeft,
    Plus,
    Alert,
    Window,
    Reset,
}

/// Loads Segoe UI (regular and bold) from the Windows fonts folder.
/// The bundled default fonts remain as fallback for other scripts.
pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let default_prop = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut prop: Vec<String> = Vec::new();
    let mut bold_family: Vec<String> = Vec::new();
    let load = |name: &str, file: &str, fonts: &mut egui::FontDefinitions| -> bool {
        match std::fs::read(format!("C:\\Windows\\Fonts\\{file}")) {
            Ok(bytes) => {
                fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_owned(bytes)));
                true
            }
            Err(_) => false,
        }
    };
    if load("segoeuib", "segoeuib.ttf", &mut fonts) {
        prop.push("segoeuib".to_string());
        bold_family.push("segoeuib".to_string());
    }
    if load("segoeui", "segoeui.ttf", &mut fonts) {
        prop.push("segoeui".to_string());
        bold_family.push("segoeui".to_string());
    }
    prop.extend(default_prop.iter().cloned());
    if bold_family.is_empty() {
        bold_family = prop.clone();
    } else {
        bold_family.extend(default_prop);
    }
    fonts.families.insert(FontFamily::Proportional, prop);
    fonts.families.insert(FontFamily::Name("bold".into()), bold_family);
    ctx.set_fonts(fonts);
}

const TAU: f32 = std::f32::consts::TAU;

/// Paints a vector icon centered at `c` with nominal size `s`.
/// `bg` is only used to cut the crescent out of the moon icon.
pub fn paint_icon(p: &Painter, icon: Icon, c: Pos2, s: f32, color: Color32, bg: Color32) {
    let sw = (s * 0.11).max(1.3);
    let line = Stroke::new(sw, color);
    let line_fn = |pts: Vec<Pos2>, w: f32| egui::Shape::line(pts, Stroke::new(w, color));
    match icon {
        Icon::Power => {
            let c2 = Pos2::new(c.x, c.y + s * 0.05);
            let r = s * 0.36;
            let mut pts = Vec::new();
            let n = 30;
            let a0 = -48.0f32.to_radians();
            let a1 = 228.0f32.to_radians();
            for i in 0..=n {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                pts.push(Pos2::new(c2.x + r * a.cos(), c2.y + r * a.sin()));
            }
            p.add(line_fn(pts, sw));
            p.line_segment([Pos2::new(c.x, c.y - s * 0.44), Pos2::new(c.x, c.y - s * 0.04)], line);
        }
        Icon::Moon => {
            p.circle_filled(Pos2::new(c.x - s * 0.04, c.y), s * 0.38, color);
            p.circle_filled(Pos2::new(c.x + s * 0.16, c.y - s * 0.14), s * 0.32, bg);
            p.circle_filled(Pos2::new(c.x + s * 0.28, c.y - s * 0.30), s * 0.06, color);
        }
        Icon::Monitor => {
            let r = Rect::from_center_size(Pos2::new(c.x, c.y - s * 0.08), Vec2::new(s * 0.80, s * 0.52));
            p.rect_stroke(r, CornerRadius::same((s * 0.10).round().max(1.0) as u8), Stroke::new(sw * 0.9, color), StrokeKind::Middle);
            p.line_segment([Pos2::new(c.x, c.y + s * 0.18), Pos2::new(c.x, c.y + s * 0.33)], line);
            p.line_segment([Pos2::new(c.x - s * 0.24, c.y + s * 0.34), Pos2::new(c.x + s * 0.24, c.y + s * 0.34)], line);
        }
        Icon::Sun => {
            p.circle_filled(c, s * 0.19, color);
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0;
                let (sn, cs) = a.sin_cos();
                p.line_segment(
                    [
                        Pos2::new(c.x + cs * s * 0.31, c.y + sn * s * 0.31),
                        Pos2::new(c.x + cs * s * 0.44, c.y + sn * s * 0.44),
                    ],
                    Stroke::new(sw, color),
                );
            }
        }
        Icon::Check => {
            p.add(line_fn(
                vec![
                    Pos2::new(c.x - s * 0.32, c.y + s * 0.02),
                    Pos2::new(c.x - s * 0.08, c.y + s * 0.26),
                    Pos2::new(c.x + s * 0.34, c.y - s * 0.26),
                ],
                sw * 1.25,
            ));
        }
        Icon::ChevronRight => {
            p.add(line_fn(
                vec![
                    Pos2::new(c.x - s * 0.14, c.y - s * 0.27),
                    Pos2::new(c.x + s * 0.13, c.y),
                    Pos2::new(c.x - s * 0.14, c.y + s * 0.27),
                ],
                sw,
            ));
        }
        Icon::ChevronLeft => {
            p.add(line_fn(
                vec![
                    Pos2::new(c.x + s * 0.14, c.y - s * 0.27),
                    Pos2::new(c.x - s * 0.13, c.y),
                    Pos2::new(c.x + s * 0.14, c.y + s * 0.27),
                ],
                sw,
            ));
        }
        Icon::Plus => {
            let d = s * 0.30;
            p.line_segment([Pos2::new(c.x - d, c.y), Pos2::new(c.x + d, c.y)], line);
            p.line_segment([Pos2::new(c.x, c.y - d), Pos2::new(c.x, c.y + d)], line);
        }
        Icon::Alert => {
            p.circle_stroke(c, s * 0.40, Stroke::new(sw, color));
            p.line_segment([Pos2::new(c.x, c.y - s * 0.20), Pos2::new(c.x, c.y + s * 0.05)], Stroke::new(sw * 1.1, color));
            p.circle_filled(Pos2::new(c.x, c.y + s * 0.22), s * 0.075, color);
        }
        Icon::Window => {
            let r = Rect::from_center_size(Pos2::new(c.x, c.y), Vec2::new(s * 0.82, s * 0.70));
            p.rect_stroke(r, CornerRadius::same((s * 0.10).round().max(1.0) as u8), Stroke::new(sw * 0.9, color), StrokeKind::Middle);
            p.line_segment([Pos2::new(r.left(), r.top() + s * 0.20), Pos2::new(r.right(), r.top() + s * 0.20)], Stroke::new(sw * 0.75, color));
            p.circle_filled(Pos2::new(r.left() + s * 0.12, r.top() + s * 0.10), s * 0.04, color);
        }
        Icon::Reset => {
            // Clockwise circular arrow with a gap and an arrow head at the top right.
            let r = s * 0.33;
            let a0 = -55.0f32.to_radians();
            let a1 = 245.0f32.to_radians();
            let mut pts = Vec::new();
            let n = 26;
            for i in 0..=n {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            p.add(line_fn(pts, sw));
            let tip = Pos2::new(c.x + r * a0.cos(), c.y + r * a0.sin());
            let dir = a0 + std::f32::consts::FRAC_PI_2;
            let hl = s * 0.24;
            let spread = 0.7f32;
            for off in [-spread, spread] {
                let a = dir + std::f32::consts::PI + off;
                p.line_segment([tip, Pos2::new(tip.x + hl * a.cos(), tip.y + hl * a.sin())], line);
            }
        }
    }
}

/// Returns `text` or a shortened version ending with "…" that fits into `max_w`.
pub fn fit_text(p: &Painter, text: &str, font: FontId, max_w: f32) -> String {
    let g = p.layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE);
    if g.size().x <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut n = chars.len();
    while n > 1 {
        n -= 1;
        let mut cand: String = chars[..n].iter().collect();
        let trimmed = cand.trim_end().len();
        cand.truncate(trimmed);
        cand.push('…');
        let gw = p.layout_no_wrap(cand.clone(), font.clone(), Color32::WHITE).size().x;
        if gw <= max_w {
            return cand;
        }
    }
    "…".to_string()
}

/// Paints a wrapped paragraph and allocates the needed space. Returns the height.
pub fn paragraph(ui: &mut Ui, w: f32, text: &str, font: FontId, color: Color32) -> f32 {
    let galley = ui.painter().layout(text.to_owned(), font, color, w);
    let h = galley.size().y;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    ui.painter().galley(Pos2::new(rect.left(), rect.top()), galley, color);
    h
}

/// Paints a centered wrapped paragraph.
pub fn paragraph_centered(ui: &mut Ui, w: f32, text: &str, font: FontId, color: Color32) -> f32 {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, w);
    job.halign = egui::Align::Center;
    let galley = ui.painter().layout_job(job);
    let h = galley.size().y;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    ui.painter().galley(Pos2::new(rect.center().x, rect.top()), galley, color);
    h
}

pub fn section_label(ui: &mut Ui, w: f32, text: &str, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::hover());
    ui.painter().text(Pos2::new(rect.left() + 2.0, rect.center().y), Align2::LEFT_CENTER, text, fonts::bold(11.0), pal.text_faint);
}

pub fn paint_checkbox(p: &Painter, rect: Rect, checked: bool, enabled: bool, pal: &Palette, hovered: bool) {
    let bg = if checked {
        if enabled {
            pal.accent
        } else {
            theme::mix(pal.accent, pal.bg, 0.5)
        }
    } else {
        if enabled { pal.field_bg } else { pal.disabled_bg }
    };
    let border = if checked {
        bg
    } else if hovered && enabled {
        pal.accent
    } else {
        pal.field_border
    };
    p.rect(rect, CornerRadius::same(5), bg, Stroke::new(1.4_f32, border), StrokeKind::Inside);
    if checked {
        paint_icon(p, Icon::Check, rect.center(), rect.width() * 0.62, pal.white, bg);
    }
}

/// Action selection card (radio style) with icon, title and description.
pub fn card(ui: &mut Ui, w: f32, selected: bool, enabled: bool, icon: Icon, title: &str, desc: &str, pal: &Palette) -> Response {
    let h = 58.0;
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    let p = ui.painter();
    let hovered = enabled && resp.hovered();
    let bg = if selected {
        if enabled { pal.accent_soft } else { theme::mix(pal.accent_soft, pal.bg, 0.45) }
    } else if hovered {
        pal.panel_hover
    } else {
        pal.panel
    };
    let border = if selected {
        if enabled { pal.accent } else { theme::mix(pal.accent, pal.bg, 0.5) }
    } else {
        pal.card_border
    };
    p.rect(rect, CornerRadius::same(10), bg, Stroke::new(if selected { 1.6_f32 } else { 1.0_f32 }, border), StrokeKind::Inside);
    // Radio indicator
    let rc = Pos2::new(rect.left() + 17.0, rect.top() + 20.0);
    if selected {
        let col = if enabled { pal.accent } else { theme::mix(pal.accent, pal.bg, 0.5) };
        p.circle_filled(rc, 8.0, col);
        p.circle_filled(rc, 3.1, pal.white);
    } else {
        p.circle_stroke(rc, 7.2, Stroke::new(1.5_f32, if hovered { pal.text_muted } else { pal.text_faint }));
    }
    // Icon disc
    let ic = Pos2::new(rect.left() + 43.0, rect.top() + 20.0);
    let (ic_bg, ic_fg) = if selected {
        let a = if enabled { pal.accent } else { theme::mix(pal.accent, pal.bg, 0.5) };
        (a, pal.white)
    } else {
        (pal.track, if enabled { pal.text_muted } else { pal.disabled_text })
    };
    p.circle_filled(ic, 12.0, ic_bg);
    paint_icon(p, icon, ic, 14.5, ic_fg, ic_bg);
    // Title
    let tcol = if enabled { pal.text } else { pal.disabled_text };
    let title_fit = fit_text(p, title, fonts::bold(13.5), w - 62.0 - 8.0);
    p.text(Pos2::new(rect.left() + 62.0, rect.top() + 20.0), Align2::LEFT_CENTER, title_fit, fonts::bold(13.5), tcol);
    // Description
    let dcol = if !enabled {
        pal.disabled_text
    } else if selected {
        theme::mix(pal.text_muted, pal.accent, 0.25)
    } else {
        pal.text_muted
    };
    let desc_fit = fit_text(p, desc, fonts::regular(10.0), w - 24.0);
    p.text(Pos2::new(rect.left() + 15.0, rect.top() + 42.0), Align2::LEFT_CENTER, desc_fit, fonts::regular(10.0), dcol);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

#[allow(clippy::too_many_arguments)]
pub fn button(
    ui: &mut Ui,
    w: f32,
    h: f32,
    label: &str,
    font: FontId,
    bg: Color32,
    hover_bg: Color32,
    fg: Color32,
    border: Option<Color32>,
    enabled: bool,
    radius: u8,
    pal: &Palette,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    let p = ui.painter();
    let hovered = enabled && resp.hovered();
    let (fill, tcol) = if !enabled {
        (pal.disabled_bg, pal.disabled_text)
    } else if resp.is_pointer_button_down_on() {
        (theme::mix(hover_bg, Color32::BLACK, 0.08), fg)
    } else if hovered {
        (hover_bg, fg)
    } else {
        (bg, fg)
    };
    let stroke = match border {
        Some(c) if enabled => Stroke::new(1.0_f32, c),
        _ => Stroke::NONE,
    };
    p.rect(rect, CornerRadius::same(radius), fill, stroke, StrokeKind::Inside);
    let fit = fit_text(p, label, font.clone(), w - 16.0);
    p.text(rect.center(), Align2::CENTER_CENTER, fit, font, tcol);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Filled accent button used for primary actions (OK, Yes).
pub fn primary_button(ui: &mut Ui, w: f32, h: f32, label: &str, pal: &Palette) -> Response {
    button(ui, w, h, label, fonts::bold(13.5), pal.accent, pal.accent_hover, pal.white, None, true, 9, pal)
}

/// Outlined neutral button used for secondary actions (Refresh, No).
pub fn outline_button(ui: &mut Ui, w: f32, h: f32, label: &str, pal: &Palette) -> Response {
    button(ui, w, h, label, fonts::bold(13.0), pal.panel, pal.panel_hover, pal.text, Some(pal.card_border), true, 9, pal)
}

/// Secondary full-width button with an optional left icon and right chevron.
pub fn wide_button(ui: &mut Ui, w: f32, h: f32, label: &str, left_icon: Option<Icon>, right_chevron: bool, enabled: bool, pal: &Palette) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    let p = ui.painter();
    let hovered = enabled && resp.hovered();
    let (bg, border, fg, ic) = if !enabled {
        (pal.disabled_bg, pal.card_border, pal.disabled_text, pal.disabled_text)
    } else if hovered {
        (pal.panel_hover, pal.accent, pal.text, pal.accent)
    } else {
        (pal.panel, pal.card_border, pal.text, pal.text_muted)
    };
    p.rect(rect, CornerRadius::same(9), bg, Stroke::new(1.0_f32, border), StrokeKind::Inside);
    let mut tx = rect.left() + 12.0;
    if let Some(i) = left_icon {
        let c = Pos2::new(rect.left() + 19.0, rect.center().y);
        paint_icon(p, i, c, 15.0, ic, bg);
        tx = rect.left() + 32.0;
    }
    let max_w = (rect.right() - 12.0 - 14.0 - tx).max(40.0);
    let fit = fit_text(p, label, fonts::regular(12.0), max_w);
    p.text(Pos2::new(tx, rect.center().y), Align2::LEFT_CENTER, fit, fonts::regular(12.0), fg);
    if right_chevron {
        paint_icon(p, Icon::ChevronRight, Pos2::new(rect.right() - 14.0, rect.center().y), 13.0, ic, bg);
    }
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Checkbox row with label. Returns the row response (clicked = toggled).
pub fn check_row(ui: &mut Ui, w: f32, h: f32, label: &str, checked: bool, enabled: bool, pal: &Palette) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    let p = ui.painter();
    let hovered = enabled && resp.hovered();
    let box_rect = Rect::from_min_size(Pos2::new(rect.left() + 1.0, rect.center().y - 9.0), Vec2::new(18.0, 18.0));
    paint_checkbox(p, box_rect, checked, enabled, pal, hovered);
    let col = if enabled { pal.text } else { pal.disabled_text };
    let fit = fit_text(p, label, fonts::regular(12.5), w - 32.0);
    p.text(Pos2::new(box_rect.right() + 10.0, rect.center().y), Align2::LEFT_CENTER, fit, fonts::regular(12.5), col);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Segmented control. Returns the index of the clicked segment.
pub fn segmented(ui: &mut Ui, w: f32, h: f32, keys: &[&str], labels: &[&str], selected: &str, enabled: bool, pal: &Palette) -> Option<usize> {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let p = ui.painter().clone();
    let track_bg = if enabled { pal.track } else { pal.disabled_bg };
    p.rect_filled(rect, CornerRadius::same(9), track_bg);
    let n = keys.len().max(1);
    let pad = 3.0;
    let seg_w = (rect.width() - 2.0 * pad) / n as f32;
    let mut clicked = None;
    for i in 0..keys.len() {
        let r = Rect::from_min_size(Pos2::new(rect.left() + pad + i as f32 * seg_w, rect.top() + pad), Vec2::new(seg_w, rect.height() - 2.0 * pad));
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let resp = ui.interact(r, ui.id().with(("seg", i)), sense);
        let sel = keys[i] == selected;
        let hov = enabled && resp.hovered();
        if sel {
            let bg = if enabled { pal.panel } else { theme::mix(pal.panel, pal.disabled_bg, 0.5) };
            p.rect(r, CornerRadius::same(7), bg, Stroke::new(1.0_f32, pal.card_border), StrokeKind::Inside);
        } else if hov {
            p.rect_filled(r, CornerRadius::same(7), theme::mix(track_bg, pal.panel, 0.45));
        }
        let (font, col) = if sel {
            (fonts::bold(11.5), if enabled { pal.accent } else { pal.disabled_text })
        } else {
            (fonts::regular(11.5), if !enabled { pal.disabled_text } else if hov { pal.text } else { pal.text_muted })
        };
        p.text(r.center(), Align2::CENTER_CENTER, labels.get(i).copied().unwrap_or(""), font, col);
        if enabled && resp.clicked() {
            clicked = Some(i);
        }
        if enabled {
            let _ = resp.on_hover_cursor(CursorIcon::PointingHand);
        }
    }
    clicked
}

/// Numeric input field painted at an exact rect (does not consume layout space).
/// `pad2` formats the value with two digits (seconds). Arrow up/down change the value while focused.
/// While the field is focused, the edited text is kept in egui's temporary memory, so the
/// value itself stays a number.
#[allow(clippy::too_many_arguments)]
pub fn num_field_at(
    ui: &mut Ui,
    rect: Rect,
    id_salt: &str,
    value: &mut u32,
    max_len: usize,
    max_val: u32,
    min_val: u32,
    pal: &Palette,
    enabled: bool,
    pad2: bool,
) -> Response {
    let id = ui.id().with(id_salt);
    let had_focus = ui.memory(|m| m.has_focus(id));
    let fmt = |v: u32| if pad2 { format!("{:02}", v) } else { v.to_string() };
    let mut buf: String = if had_focus {
        ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| fmt(*value))
    } else {
        fmt(*value)
    };
    if had_focus && enabled {
        let (up, down) = ui.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown)));
        if up || down {
            let cur = *value as i64;
            let nv = if up { cur + 1 } else { cur - 1 };
            *value = nv.clamp(min_val as i64, max_val as i64) as u32;
            buf = fmt(*value);
        }
    }
    let p = ui.painter().clone();
    let hovered = enabled && ui.rect_contains_pointer(rect);
    let bg = if enabled { pal.field_bg } else { pal.disabled_bg };
    let border = if had_focus && enabled {
        pal.accent
    } else if hovered {
        if pal.dark { pal.text_faint } else { pal.text_muted }
    } else {
        pal.field_border
    };
    p.rect(rect, CornerRadius::same(8), bg, Stroke::new(if had_focus && enabled { 1.6_f32 } else { 1.0_f32 }, border), StrokeKind::Inside);
    let text_color = if enabled { pal.text } else { pal.disabled_text };
    let desired = (rect.width() - 14.0).max(20.0);
    let margin_y = ((rect.height() - 19.0) / 2.0).floor().clamp(0.0, 20.0) as i8;
    let resp = ui.put(
        rect,
        TextEdit::singleline(&mut buf)
            .id(id)
            .frame(false)
            .font(fonts::regular(14.0))
            .text_color(text_color)
            .desired_width(desired)
            .margin(egui::Margin::symmetric(6, margin_y))
            .char_limit(max_len)
            .horizontal_align(egui::Align::Center)
            .interactive(enabled),
    );
    if resp.changed() {
        let filtered: String = buf.chars().filter(|c| c.is_ascii_digit()).take(max_len).collect();
        *value = filtered.parse::<u32>().unwrap_or(0).min(max_val);
        buf = filtered;
    }
    if resp.lost_focus() && enabled {
        *value = (*value).clamp(min_val, max_val);
        buf = fmt(*value);
    }
    if had_focus || resp.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, buf));
    }
    if enabled && hovered {
        ui.ctx().set_cursor_icon(CursorIcon::Text);
    }
    resp
}
