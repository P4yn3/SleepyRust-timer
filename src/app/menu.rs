use super::*;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, Id, Order, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
    ViewportCommand,
};
use tray_icon::menu::accelerator::Accelerator;
use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};

use crate::widgets::{self, fonts, Icon};

#[derive(Clone, Copy, Debug)]
enum MAct {
    Settings,
    OpenProfile,
    OpenAutostart,
    Quit,
    ToggleTop,
    SetDark(bool),
    SetLang(Lang),
    About,
    CmdLine,
    Help,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowKind {
    Header,
    Divider,
    Item,
}

struct MenuRow {
    kind: RowKind,
    label: String,
    action: Option<MAct>,
    checked: bool,
    danger: bool,
}

impl MenuRow {
    fn header(label: &str) -> Self {
        Self { kind: RowKind::Header, label: label.to_string(), action: None, checked: false, danger: false }
    }
    fn divider() -> Self {
        Self { kind: RowKind::Divider, label: String::new(), action: None, checked: false, danger: false }
    }
    fn item(label: &str, action: MAct) -> Self {
        Self { kind: RowKind::Item, label: label.to_string(), action: Some(action), checked: false, danger: matches!(action, MAct::Quit) }
    }
    fn check(label: &str, checked: bool, action: MAct) -> Self {
        Self { kind: RowKind::Item, label: label.to_string(), action: Some(action), checked, danger: false }
    }
}

pub(super) fn build_tray_menu(active: bool, lang: Lang) -> Menu {
    let t = tr(lang);
    let menu = Menu::new();
    let open = MenuItem::with_id("open", t.tray_open, true, None::<Accelerator>);
    let _ = menu.append(&open);
    if active {
        let _ = menu.append(&PredefinedMenuItem::separator());
        let cancel = MenuItem::with_id("cancel", t.tray_cancel, true, None::<Accelerator>);
        let _ = menu.append(&cancel);
    }
    let _ = menu.append(&PredefinedMenuItem::separator());
    let quit = MenuItem::with_id("quit", t.tray_quit, true, None::<Accelerator>);
    let _ = menu.append(&quit);
    menu
}

impl SleepyRustApp {
    fn menu_rows(&self) -> Vec<MenuRow> {
        let t = tr(self.lang);
        let mut v = Vec::new();
        v.push(MenuRow::header(t.m_file));
        v.push(MenuRow::item(t.m_settings, MAct::Settings));
        v.push(MenuRow::item(t.m_open_profile, MAct::OpenProfile));
        v.push(MenuRow::item(t.m_open_autostart, MAct::OpenAutostart));
        v.push(MenuRow::item(t.m_quit, MAct::Quit));
        v.push(MenuRow::divider());
        v.push(MenuRow::header(t.m_view));
        v.push(MenuRow::check(t.m_always_top, self.cfg.always_on_top, MAct::ToggleTop));
        v.push(MenuRow::check(t.m_dark, self.cfg.dark, MAct::SetDark(true)));
        v.push(MenuRow::check(t.m_light, !self.cfg.dark, MAct::SetDark(false)));
        v.push(MenuRow::divider());
        v.push(MenuRow::header(t.m_language));
        v.push(MenuRow::check("Deutsch", self.lang == Lang::De, MAct::SetLang(Lang::De)));
        v.push(MenuRow::check("English", self.lang == Lang::En, MAct::SetLang(Lang::En)));
        v.push(MenuRow::divider());
        v.push(MenuRow::header(t.m_help));
        v.push(MenuRow::item(t.m_about, MAct::About));
        v.push(MenuRow::item(t.m_cmdline, MAct::CmdLine));
        v.push(MenuRow::item(t.m_help_item, MAct::Help));
        v
    }

    fn do_menu_action(&mut self, act: MAct, ctx: &Context) {
        match act {
            MAct::Settings => {
                self.page = Page::Settings;
            }
            MAct::OpenProfile => {
                let dir = self.cfg_path.parent().map(|p| p.to_path_buf());
                if let Some(d) = dir {
                    self.open_folder(d);
                }
            }
            MAct::OpenAutostart => self.open_autostart(),
            MAct::Quit => {
                if self.run.is_some() {
                    self.confirm = Some(Confirm::Quit);
                } else {
                    self.quit_now(ctx);
                }
            }
            MAct::ToggleTop => {
                self.cfg.always_on_top = !self.cfg.always_on_top;
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.cfg.always_on_top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                }));
                self.save_cfg();
            }
            MAct::SetDark(d) => self.set_dark(ctx, d),
            MAct::SetLang(l) => self.set_lang(l),
            MAct::About => self.page = Page::About,
            MAct::CmdLine => self.page = Page::CommandLine,
            MAct::Help => self.page = Page::Help,
        }
    }

    pub(super) fn draw_menu(&mut self, ctx: &Context) {
        let pal = self.pal;
        let screen = ctx.screen_rect();
        let mut close = false;
        egui::Area::new(Id::new("menu_backdrop"))
            .order(Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (_, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                if resp.clicked() {
                    close = true;
                }
            });
        let rows = self.menu_rows();
        let mut h = 2.0 * MENU_PAD;
        for row in &rows {
            h += match row.kind {
                RowKind::Header => MENU_HEADER_H,
                RowKind::Divider => MENU_DIV_H,
                RowKind::Item => MENU_ITEM_H,
            };
        }
        let origin = Pos2::new(
            (screen.right() - 8.0 - MENU_W).max(screen.left() + 6.0),
            (self.menu_btn_rect.bottom() + 6.0).min(screen.bottom() - h - 6.0).max(screen.top() + 6.0),
        );
        let mut chosen: Option<MAct> = None;
        egui::Area::new(Id::new("menu_popup"))
            .order(Order::Foreground)
            .fixed_pos(origin)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(MENU_W, h), Sense::hover());
                let p = ui.painter().clone();
                let shadow = Color32::from_black_alpha(if pal.dark { 90 } else { 26 });
                p.rect_filled(rect.translate(Vec2::new(0.0, 2.0)), CornerRadius::same(11), shadow);
                p.rect(rect, CornerRadius::same(10), pal.menu_bg, Stroke::new(1.0_f32, pal.card_border), StrokeKind::Inside);
                let mut y = rect.top() + MENU_PAD;
                for (i, row) in rows.iter().enumerate() {
                    match row.kind {
                        RowKind::Header => {
                            p.text(
                                Pos2::new(rect.left() + 14.0, y + MENU_HEADER_H / 2.0),
                                Align2::LEFT_CENTER,
                                row.label.as_str(),
                                fonts::bold(10.0),
                                pal.text_faint,
                            );
                            y += MENU_HEADER_H;
                        }
                        RowKind::Divider => {
                            let ly = (y + MENU_DIV_H / 2.0).round() + 0.5;
                            p.hline((rect.left() + 8.0)..=(rect.right() - 8.0), ly, Stroke::new(1.0_f32, pal.separator));
                            y += MENU_DIV_H;
                        }
                        RowKind::Item => {
                            let r = Rect::from_min_size(Pos2::new(rect.left() + 5.0, y), Vec2::new(MENU_W - 10.0, MENU_ITEM_H));
                            let resp = ui
                                .interact(r, ui.id().with(("menu_item", i)), Sense::click())
                                .on_hover_cursor(CursorIcon::PointingHand);
                            let hov = resp.hovered();
                            if hov {
                                p.rect_filled(r, CornerRadius::same(6), pal.menu_hover);
                            }
                            let col = if row.danger && !hov { pal.danger } else { pal.text };
                            p.text(
                                Pos2::new(r.left() + 10.0, r.center().y),
                                Align2::LEFT_CENTER,
                                row.label.as_str(),
                                fonts::regular(12.5),
                                col,
                            );
                            if row.checked {
                                widgets::paint_icon(&p, Icon::Check, Pos2::new(r.right() - 14.0, r.center().y), 13.0, pal.accent, pal.menu_hover);
                            }
                            if resp.clicked() {
                                chosen = row.action;
                            }
                            y += MENU_ITEM_H;
                        }
                    }
                }
            });
        if let Some(act) = chosen {
            self.menu_open = false;
            self.do_menu_action(act, ctx);
        }
        if close {
            self.menu_open = false;
        }
    }
}
