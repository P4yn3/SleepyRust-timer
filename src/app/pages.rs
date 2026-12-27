use super::*;

use chrono::{Datelike, Local};
use eframe::egui::{
    self, Align2, CornerRadius, CursorIcon, Frame, Margin, Pos2, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    Vec2, ViewportCommand,
};

use crate::config::Reoff;
use crate::i18n::Tr;
use crate::widgets::{self, fonts, Icon};

impl SleepyRustApp {
    pub(super) fn draw(&mut self, ctx: &Context) {
        let pal = self.pal;
        let mut used_h = 0.0f32;
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(pal.bg).inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let avail_w = ui.available_width();
                let cw = (avail_w - 2.0 * PAD).max(100.0);
                ui.add_space(TOP_PAD);
                let top = ui.cursor().top();
                let mut bottom = top;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(PAD);
                    ui.vertical(|ui| {
                        ui.set_width(cw);
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        self.draw_content(ui, cw);
                        bottom = ui.min_rect().bottom();
                    });
                });
                used_h = bottom + BOTTOM_PAD;
            });
        if self.menu_open {
            self.draw_menu(ctx);
        }
        if let Some(ir) = ctx.input(|i| i.viewport().inner_rect) {
            if (ir.width() - WIDTH).abs() < 40.0 && (ir.height() - used_h).abs() > 0.6 && used_h > 60.0 {
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(WIDTH, used_h)));
            }
        }
    }

    fn draw_content(&mut self, ui: &mut Ui, w: f32) {
        if let Some(c) = self.confirm {
            self.draw_confirm(ui, w, c);
            return;
        }
        match self.page {
            Page::Main => self.draw_main(ui, w),
            Page::Settings => self.draw_settings(ui, w),
            Page::Programs => self.draw_programs(ui, w),
            Page::RunningPrograms => self.draw_running_programs(ui, w),
            Page::About => self.draw_about(ui, w),
            Page::CommandLine => self.draw_commandline(ui, w),
            Page::Help => self.draw_help(ui, w),
        }
    }

    fn draw_header(&mut self, ui: &mut Ui, w: f32) {
        let pal = self.pal;
        let t = tr(self.lang);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::hover());
        let p = ui.painter().clone();
        let logo = Rect::from_min_size(Pos2::new(rect.left(), rect.center().y - 12.0), Vec2::new(24.0, 24.0));
        p.rect_filled(logo, CornerRadius::same(7), pal.accent);
        widgets::paint_icon(&p, Icon::Moon, logo.center(), 15.0, pal.white, pal.accent);
        p.text(Pos2::new(logo.right() + 8.0, rect.center().y), Align2::LEFT_CENTER, t.app_title, fonts::bold(17.0), pal.text);

        let theme_rect = Rect::from_min_size(Pos2::new(rect.right() - 30.0, rect.center().y - 14.0), Vec2::new(30.0, 28.0));
        let theme_resp = ui.interact(theme_rect, ui.id().with("theme_btn"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let tbg = if theme_resp.hovered() { pal.panel_hover } else { pal.panel };
        p.rect(theme_rect, CornerRadius::same(8), tbg, Stroke::new(1.0_f32, pal.card_border), StrokeKind::Inside);
        if pal.dark {
            widgets::paint_icon(&p, Icon::Sun, theme_rect.center(), 15.0, pal.text_muted, tbg);
        } else {
            widgets::paint_icon(&p, Icon::Moon, theme_rect.center(), 15.0, pal.text_muted, tbg);
        }

        let menu_rect = Rect::from_min_size(Pos2::new(theme_rect.left() - 6.0 - 58.0, theme_rect.top()), Vec2::new(58.0, 28.0));
        let menu_resp = ui.interact(menu_rect, ui.id().with("menu_btn"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let (mbg, mborder, mfg) = if self.menu_open {
            (pal.accent_soft, pal.accent, pal.accent)
        } else if menu_resp.hovered() {
            (pal.panel_hover, pal.card_border, pal.text)
        } else {
            (pal.panel, pal.card_border, pal.text)
        };
        p.rect(menu_rect, CornerRadius::same(8), mbg, Stroke::new(1.0_f32, mborder), StrokeKind::Inside);
        p.text(menu_rect.center(), Align2::CENTER_CENTER, t.menu, fonts::regular(12.0), mfg);
        self.menu_btn_rect = menu_rect;

        if theme_resp.clicked() {
            let d = !self.cfg.dark;
            self.set_dark(ui.ctx(), d);
        }
        if menu_resp.clicked() {
            self.menu_open = !self.menu_open;
        }
    }

    fn draw_main(&mut self, ui: &mut Ui, w: f32) {
        let pal = self.pal;
        let t = tr(self.lang);
        let running = self.run.is_some();
        let mut pick_action: Option<Action> = None;
        let mut main_clicked = false;
        let mut open_programs = false;
        let mut restart_t1 = false;
        let mut save = false;

        self.draw_header(ui, w);
        ui.add_space(10.0);

        let cur_action = self.current_action();
        for act in [Action::Shutdown, Action::Sleep, Action::Screen] {
            let (icon, title, desc) = match act {
                Action::Shutdown => (Icon::Power, t.act_shutdown, t.desc_shutdown),
                Action::Sleep => (Icon::Moon, t.act_sleep, t.desc_sleep),
                Action::Screen => (Icon::Monitor, t.act_screen, t.desc_screen),
            };
            let resp = widgets::card(ui, w, cur_action == act, !running, icon, title, desc, &pal);
            if resp.clicked() && !running {
                pick_action = Some(act);
            }
            ui.add_space(6.0);
        }
        ui.add_space(4.0);

        match cur_action {
            Action::Shutdown => {
                time_row(ui, w, &pal, t, "shutdown", t.countdown, &mut self.cfg.shutdown_min, &mut self.cfg.shutdown_sec, !running, &mut save);
            }
            Action::Sleep => {
                if running {
                    // The Timer 1 row is a reset button while Sleep mode runs.
                    if reset_row(ui, w, &pal, t.timer1, t.t1_restart, t.t1_restart_tip) {
                        restart_t1 = true;
                    }
                } else {
                    time_row(ui, w, &pal, t, "sleep1", t.timer1, &mut self.cfg.sleep1_min, &mut self.cfg.sleep1_sec, true, &mut save);
                }
                ui.add_space(4.0);
                time_row(ui, w, &pal, t, "sleep2", t.timer2, &mut self.cfg.sleep2_min, &mut self.cfg.sleep2_sec, !running, &mut save);
            }
            Action::Screen => {
                time_row(ui, w, &pal, t, "sleep1", t.timer, &mut self.cfg.sleep1_min, &mut self.cfg.sleep1_sec, !running, &mut save);
            }
        }

        if cur_action != Action::Shutdown {
            ui.add_space(8.0);
            let n = self.cfg.programs.len();
            let label = t.programs_button(n);
            let resp = widgets::wide_button(ui, w, 36.0, &label, Some(Icon::Window), true, !running, &pal);
            if resp.clicked() && !running {
                open_programs = true;
            }
        }

        if cur_action == Action::Sleep {
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, 14.0), Sense::hover());
            ui.painter().text(Pos2::new(r.left() + 2.0, r.center().y), Align2::LEFT_CENTER, t.reoff_label, fonts::regular(11.0), pal.text_muted);
            ui.add_space(4.0);
            let options = [Reoff::One, Reoff::Two, Reoff::Five, Reoff::Custom];
            let keys = ["1", "2", "5", "custom"];
            let labels = [t.reoff_1, t.reoff_2, t.reoff_5, t.reoff_custom];
            if let Some(i) = widgets::segmented(ui, w, 32.0, &keys, &labels, self.cfg.reoff.key(), !running, &pal) {
                self.cfg.reoff = options[i];
                save = true;
            }
            if self.cfg.reoff == Reoff::Custom {
                ui.add_space(6.0);
                let enabled = !running;
                let (row, _) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::hover());
                let lab_col = if running { pal.disabled_text } else { pal.text_muted };
                ui.painter().text(Pos2::new(row.left() + 2.0, row.center().y), Align2::LEFT_CENTER, t.custom_min_label, fonts::regular(12.0), lab_col);
                let frect = Rect::from_min_size(Pos2::new(row.right() - 28.0 - 64.0, row.top()), Vec2::new(64.0, 32.0));
                ui.painter().text(Pos2::new(frect.right() + 6.0, row.center().y), Align2::LEFT_CENTER, t.min, fonts::regular(11.5), lab_col);
                let resp = widgets::num_field_at(ui, frect, "reoff_custom", &mut self.cfg.reoff_custom, 3, 999, 1, &pal, enabled, false);
                if resp.lost_focus() {
                    save = true;
                }
            }
        }

        ui.add_space(12.0);
        if running {
            if widgets::button(ui, w, 44.0, t.cancel_btn, fonts::bold(15.0), pal.danger, pal.danger_hover, pal.white, None, true, 10, &pal).clicked() {
                main_clicked = true;
            }
        } else {
            let ok = self.can_start();
            if widgets::button(ui, w, 44.0, t.start_btn, fonts::bold(15.0), pal.accent, pal.accent_hover, pal.white, None, ok, 10, &pal).clicked() && ok {
                main_clicked = true;
            }
        }

        if let Some(run) = &self.run {
            let (text, frac) = self.status_of(run);
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
            let frac = frac.clamp(0.0, 1.0);
            {
                let p = ui.painter();
                p.text(Pos2::new(r.left() + 1.0, r.center().y), Align2::LEFT_CENTER, &text, fonts::regular(12.0), pal.text);
                let pct = format!("{} %", (frac * 100.0).round() as i32);
                p.text(Pos2::new(r.right() - 1.0, r.center().y), Align2::RIGHT_CENTER, pct, fonts::regular(11.0), pal.text_muted);
            }
            ui.add_space(5.0);
            let (b, _) = ui.allocate_exact_size(Vec2::new(w, 5.0), Sense::hover());
            let p = ui.painter();
            p.rect_filled(b, CornerRadius::same(3), pal.track);
            if frac > 0.0 {
                let fw = (b.width() * frac).max(5.0).min(b.width());
                p.rect_filled(Rect::from_min_size(b.min, Vec2::new(fw, b.height())), CornerRadius::same(3), pal.accent);
            }
        }

        ui.add_space(12.0);
        let (sep, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
        ui.painter().rect_filled(sep, 0.0, pal.separator);
        ui.add_space(9.0);
        {
            let now_local = Local::now();
            let fmt_dt = |dt: chrono::DateTime<Local>| -> String {
                let wd = t.weekday(dt.weekday().num_days_from_monday() as usize);
                format!("{}  {}, {}", dt.format("%H:%M:%S"), wd, dt.format("%d.%m.%Y"))
            };
            let to_chrono = |d: Duration| chrono::Duration::from_std(d).unwrap_or_else(|_| chrono::Duration::zero());
            let now_val = fmt_dt(now_local);
            // Calculated points in time: action (end of countdown / Timer 1) and end of Timer 2.
            let (action_dt, t2_dt) = if let Some(run) = &self.run {
                let now_i = Instant::now();
                let at = |d: Instant| now_local + to_chrono(d.saturating_duration_since(now_i));
                let a = match run.phase {
                    Phase::Timer1 => at(run.t1_deadline),
                    Phase::Closing => now_local,
                    Phase::Timer2 => run.last_off.map(at).unwrap_or(now_local),
                };
                // Timer 2 keeps its end time also when Timer 1 was restarted.
                let t2 = run.t2_deadline.map(at).unwrap_or_else(|| a + to_chrono(run.t2_total));
                (a, t2)
            } else {
                let t1 = self.t1_duration(cur_action);
                let t2 = if cur_action == Action::Sleep { self.t2_duration() } else { Duration::ZERO };
                let a = now_local + to_chrono(t1);
                (a, a + to_chrono(t2))
            };
            let t2_label = format!("{}:", t.timer2);
            let mut lines: Vec<(&str, String)> = vec![(t.now_label, now_val), (t.action_label, fmt_dt(action_dt))];
            if cur_action == Action::Sleep {
                lines.push((t2_label.as_str(), fmt_dt(t2_dt)));
            }
            let lfont = fonts::regular(11.0);
            let vfont = fonts::regular(11.0);
            let mut lws = 0.0f32;
            for (lab, _) in &lines {
                lws = lws.max(ui.painter().layout_no_wrap(lab.to_string(), lfont.clone(), pal.text_muted).size().x);
            }
            for (lab, val) in &lines {
                let (r, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
                let p = ui.painter();
                p.text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, *lab, lfont.clone(), pal.text_muted);
                let vfit = widgets::fit_text(p, val, vfont.clone(), w - lws - 8.0);
                p.text(Pos2::new(r.left() + lws + 7.0, r.center().y), Align2::LEFT_CENTER, vfit, vfont.clone(), pal.text);
            }
        }

        if self.menu_open {
            let rows_h = 2.0 * MENU_PAD + 4.0 * MENU_HEADER_H + 12.0 * MENU_ITEM_H + 3.0 * MENU_DIV_H;
            let need = self.menu_btn_rect.bottom() + 6.0 + rows_h + 8.0;
            let have = ui.min_rect().bottom() + BOTTOM_PAD;
            if need > have + 0.5 {
                ui.allocate_exact_size(Vec2::new(1.0, need - have), Sense::hover());
            }
        }

        if let Some(a) = pick_action {
            self.cfg.action = a.key().to_string();
            save = true;
        }
        if save {
            self.save_cfg();
        }
        if open_programs {
            self.page = Page::Programs;
            self.procs_at = Instant::now() - Duration::from_secs(10);
        }
        if restart_t1 {
            self.restart_run_t1();
        }
        if main_clicked {
            if self.run.is_some() {
                if self.cfg.confirm_cancel {
                    self.confirm = Some(Confirm::Cancel);
                } else {
                    self.abort_run();
                }
            } else if self.can_start() {
                if self.cfg.confirm_start {
                    self.confirm = Some(Confirm::Start);
                } else {
                    self.start_run();
                }
            }
        }
    }

    fn draw_confirm(&mut self, ui: &mut Ui, w: f32, kind: Confirm) {
        let pal = self.pal;
        let t = tr(self.lang);
        let mut clicked: Option<bool> = None;
        ui.add_space(8.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 52.0), Sense::hover());
        let (bg, fg, icon) = match kind {
            Confirm::Start => (
                pal.accent_soft,
                pal.accent,
                match self.current_action() {
                    Action::Shutdown => Icon::Power,
                    Action::Sleep => Icon::Moon,
                    Action::Screen => Icon::Monitor,
                },
            ),
            Confirm::Cancel => (pal.danger_soft, pal.danger, Icon::Alert),
            Confirm::Quit => (pal.danger_soft, pal.danger, Icon::Alert),
        };
        ui.painter().circle_filled(r.center(), 25.0, bg);
        widgets::paint_icon(ui.painter(), icon, r.center(), 27.0, fg, bg);
        ui.add_space(8.0);
        let (title, body, primary_danger) = match kind {
            Confirm::Start => (t.confirm_start_title, t.confirm_start_body(self.cfg.action.as_str()), false),
            Confirm::Cancel => (t.confirm_cancel_title, t.confirm_cancel_body, true),
            Confirm::Quit => (t.confirm_quit_title, t.confirm_quit_body, true),
        };
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::hover());
        let title_fit = widgets::fit_text(ui.painter(), title, fonts::bold(16.0), w - 8.0);
        ui.painter().text(Pos2::new(r.center().x, r.center().y), Align2::CENTER_CENTER, title_fit, fonts::bold(16.0), pal.text);
        ui.add_space(6.0);
        widgets::paragraph_centered(ui, w - 16.0, body, fonts::regular(12.0), pal.text_muted);
        ui.add_space(16.0);
        let bw = (w - 10.0) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if widgets::outline_button(ui, bw, 40.0, t.confirm_no, &pal).clicked() {
                clicked = Some(false);
            }
            let yes = if primary_danger {
                widgets::button(ui, bw, 40.0, t.confirm_yes, fonts::bold(13.5), pal.danger, pal.danger_hover, pal.white, None, true, 9, &pal)
            } else {
                widgets::primary_button(ui, bw, 40.0, t.confirm_yes, &pal)
            };
            if yes.clicked() {
                clicked = Some(true);
            }
        });
        match clicked {
            Some(false) => {
                self.confirm = None;
            }
            Some(true) => match kind {
                Confirm::Start => {
                    self.confirm = None;
                    self.start_run();
                }
                Confirm::Cancel => {
                    self.confirm = None;
                    self.abort_run();
                }
                Confirm::Quit => {
                    self.confirm = None;
                    self.abort_run();
                    self.quit_now(ui.ctx());
                }
            },
            None => {}
        }
    }

    fn draw_page_header(&mut self, ui: &mut Ui, w: f32, title: &str) -> bool {
        let pal = self.pal;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::hover());
        let back_rect = Rect::from_min_size(Pos2::new(rect.left() - 7.0, rect.center().y - 15.0), Vec2::new(30.0, 30.0));
        let resp = ui.interact(back_rect, ui.id().with("page_back"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(back_rect, CornerRadius::same(8), pal.panel_hover);
        }
        widgets::paint_icon(p, Icon::ChevronLeft, back_rect.center(), 16.0, if resp.hovered() { pal.text } else { pal.text_muted }, pal.bg);
        let title_fit = widgets::fit_text(p, title, fonts::bold(16.5), w - 32.0);
        p.text(Pos2::new(rect.left() + 29.0, rect.center().y), Align2::LEFT_CENTER, title_fit, fonts::bold(16.5), pal.text);
        resp.clicked()
    }

    fn draw_settings(&mut self, ui: &mut Ui, w: f32) {
        let pal = self.pal;
        let t = tr(self.lang);
        let mut save = false;
        if self.draw_page_header(ui, w, t.settings_title) {
            self.page = Page::Main;
            return;
        }
        ui.add_space(10.0);
        widgets::section_label(ui, w, t.sec_security, &pal);
        ui.add_space(2.0);
        if widgets::check_row(ui, w, 32.0, t.opt_confirm_start, self.cfg.confirm_start, true, &pal).clicked() {
            self.cfg.confirm_start = !self.cfg.confirm_start;
            save = true;
        }
        if widgets::check_row(ui, w, 32.0, t.opt_confirm_cancel, self.cfg.confirm_cancel, true, &pal).clicked() {
            self.cfg.confirm_cancel = !self.cfg.confirm_cancel;
            save = true;
        }
        ui.add_space(8.0);
        widgets::section_label(ui, w, t.sec_tray, &pal);
        ui.add_space(2.0);
        if widgets::check_row(ui, w, 32.0, t.opt_show_tray, self.cfg.show_tray, true, &pal).clicked() {
            self.cfg.show_tray = !self.cfg.show_tray;
            if !self.cfg.show_tray {
                self.cfg.minimize_to_tray = false;
            }
            save = true;
        }
        // Without a tray icon, X can only quit.
        if !self.cfg.show_tray && self.cfg.minimize_to_tray {
            self.cfg.minimize_to_tray = false;
            save = true;
        }
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
        ui.painter().text(Pos2::new(r.left() + 2.0, r.center().y), Align2::LEFT_CENTER, t.close_action_label, fonts::regular(11.0), pal.text_muted);
        ui.add_space(2.0);
        let keys = ["quit", "tray"];
        let labels = [t.close_quit, t.close_tray];
        let sel = if self.cfg.minimize_to_tray { "tray" } else { "quit" };
        if let Some(i) = widgets::segmented(ui, w, 32.0, &keys, &labels, sel, true, &pal) {
            let to_tray = i == 1;
            self.cfg.minimize_to_tray = to_tray;
            if to_tray {
                self.cfg.show_tray = true;
            }
            save = true;
        }
        ui.add_space(2.0);
        if widgets::check_row(ui, w, 32.0, t.opt_remember_pos, self.cfg.remember_position, true, &pal).clicked() {
            self.cfg.remember_position = !self.cfg.remember_position;
            if !self.cfg.remember_position {
                self.cfg.win_pos = None;
            }
            save = true;
        }
        ui.add_space(10.0);
        widgets::section_label(ui, w, t.sec_defaults, &pal);
        ui.add_space(2.0);
        widgets::paragraph(ui, w - 2.0, t.defaults_hint, fonts::regular(11.5), pal.text_muted);
        ui.add_space(16.0);
        if widgets::primary_button(ui, w, 40.0, t.ok, &pal).clicked() {
            self.page = Page::Main;
        }
        if save {
            self.save_cfg();
        }
    }

    fn draw_programs(&mut self, ui: &mut Ui, w: f32) {
        let pal = self.pal;
        let t = tr(self.lang);
        let mut save = false;
        if self.draw_page_header(ui, w, t.programs_title) {
            self.page = Page::Main;
            return;
        }
        ui.add_space(4.0);
        widgets::paragraph(ui, w - 2.0, t.programs_hint, fonts::regular(10.5), pal.text_muted);
        ui.add_space(8.0);

        enum PAct {
            ToggleEnabled(usize),
            ToggleKill(usize),
            Remove(usize),
        }
        let programs = &self.cfg.programs;
        let running_exes = &self.running_exes;
        let mut actions: Vec<PAct> = Vec::new();
        if programs.is_empty() {
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, 60.0), Sense::hover());
            ui.painter().rect(r, CornerRadius::same(10), pal.panel, Stroke::new(1.0_f32, pal.card_border), StrokeKind::Inside);
            let fit = widgets::fit_text(ui.painter(), t.no_programs, fonts::regular(11.5), w - 20.0);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, fit, fonts::regular(11.5), pal.text_faint);
        } else {
            let list_h = ((programs.len() as f32) * 72.0 - 6.0).clamp(60.0, 252.0);
            ui.allocate_ui_with_layout(Vec2::new(w, list_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(w);
                ScrollArea::vertical().id_salt("programs_scroll").max_height(list_h).auto_shrink([false, false]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    for (i, prog) in programs.iter().enumerate() {
                        let rw = (ui.available_width() - 8.0).max(120.0);
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(rw, 66.0), Sense::hover());
                        let p = ui.painter().clone();
                        let exe_lower = prog.file_name().to_ascii_lowercase();
                        let is_running = running_exes.contains(&exe_lower);
                        p.rect(rect, CornerRadius::same(10), pal.panel, Stroke::new(1.0_f32, pal.card_border), StrokeKind::Inside);

                        // Active checkbox
                        let cb_rect = Rect::from_min_size(Pos2::new(rect.left() + 10.0, rect.top() + 10.0), Vec2::new(18.0, 18.0));
                        let cb = ui
                            .interact(Rect::from_min_size(Pos2::new(rect.left() + 5.0, rect.top() + 5.0), Vec2::new(28.0, 28.0)), ui.id().with(("prog_en", i)), Sense::click())
                            .on_hover_cursor(CursorIcon::PointingHand);
                        widgets::paint_checkbox(&p, cb_rect, prog.enabled, true, &pal, cb.hovered());
                        if cb.clicked() {
                            actions.push(PAct::ToggleEnabled(i));
                        }

                        // Name
                        let name = prog.display_name();
                        let name_fit = widgets::fit_text(&p, &name, fonts::bold(13.0), rw - 34.0 - 86.0);
                        p.text(Pos2::new(rect.left() + 34.0, rect.top() + 17.0), Align2::LEFT_CENTER, name_fit, fonts::bold(13.0), if prog.enabled { pal.text } else { pal.text_muted });

                        // Status
                        let (dot_col, txt_col) = if is_running { (pal.success, pal.success) } else { (pal.text_faint, pal.text_faint) };
                        let status_text = if is_running { t.running } else { t.not_running };
                        let sg = p.layout_no_wrap(status_text.to_string(), fonts::regular(10.5), txt_col);
                        let sw = sg.size().x;
                        let s_cx = rect.right() - 10.0;
                        p.text(Pos2::new(s_cx, rect.top() + 17.0), Align2::RIGHT_CENTER, status_text, fonts::regular(10.5), txt_col);
                        p.circle_filled(Pos2::new(s_cx - sw - 7.0, rect.top() + 17.0), 3.0, dot_col);

                        // Path
                        let path_fit = widgets::fit_text(&p, &prog.path, fonts::regular(10.0), rw - 46.0);
                        p.text(Pos2::new(rect.left() + 34.0, rect.top() + 35.0), Align2::LEFT_CENTER, path_fit, fonts::regular(10.0), pal.text_faint);

                        // "sofort beenden" toggle
                        let krect = Rect::from_min_size(Pos2::new(rect.left() + 29.0, rect.top() + 48.5), Vec2::new(13.0, 13.0));
                        let kresp = ui
                            .interact(Rect::from_min_size(Pos2::new(rect.left() + 22.0, rect.top() + 43.0), Vec2::new(150.0, 22.0)), ui.id().with(("prog_kill", i)), Sense::click())
                            .on_hover_cursor(CursorIcon::PointingHand);
                        widgets::paint_checkbox(&p, krect, prog.kill_now, true, &pal, kresp.hovered());
                        p.text(Pos2::new(krect.right() + 6.0, krect.center().y), Align2::LEFT_CENTER, t.kill_now, fonts::regular(10.5), if kresp.hovered() { pal.text } else { pal.text_muted });
                        if kresp.clicked() {
                            actions.push(PAct::ToggleKill(i));
                        }

                        // Remove button
                        let brect = Rect::from_min_size(Pos2::new(rect.right() - 8.0 - 68.0, rect.top() + 42.0), Vec2::new(68.0, 22.0));
                        let bresp = ui.interact(brect, ui.id().with(("prog_rm", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                        if bresp.hovered() {
                            p.rect_filled(brect, CornerRadius::same(6), pal.danger_soft);
                        }
                        p.text(brect.center(), Align2::CENTER_CENTER, t.remove, fonts::regular(10.5), pal.danger);
                        if bresp.clicked() {
                            actions.push(PAct::Remove(i));
                        }
                        ui.add_space(6.0);
                    }
                });
            });
        }
        for a in actions {
            match a {
                PAct::ToggleEnabled(i) => {
                    if let Some(p) = self.cfg.programs.get_mut(i) {
                        p.enabled = !p.enabled;
                        save = true;
                    }
                }
                PAct::ToggleKill(i) => {
                    if let Some(p) = self.cfg.programs.get_mut(i) {
                        p.kill_now = !p.kill_now;
                        save = true;
                    }
                }
                PAct::Remove(i) => {
                    if i < self.cfg.programs.len() {
                        self.cfg.programs.remove(i);
                        save = true;
                    }
                }
            }
        }

        ui.add_space(10.0);
        if widgets::outline_button(ui, w, 34.0, t.refresh, &pal).clicked() {
            self.refresh_processes_now();
        }
        ui.add_space(6.0);
        if widgets::wide_button(ui, w, 36.0, t.add_program, Some(Icon::Plus), true, true, &pal).clicked() {
            if let Some(path) = rfd::FileDialog::new().add_filter(t.filter_exe, &["exe"]).set_title(t.add_dialog_title).pick_file() {
                self.add_program_from_path(&path);
                self.procs_at = Instant::now() - Duration::from_secs(10);
            }
        }
        ui.add_space(6.0);
        if widgets::wide_button(ui, w, 36.0, t.from_running, Some(Icon::Window), true, true, &pal).clicked() {
            self.page = Page::RunningPrograms;
            self.refresh_processes_now();
        }
        ui.add_space(10.0);
        if widgets::primary_button(ui, w, 40.0, t.ok, &pal).clicked() {
            self.page = Page::Main;
        }
        if save {
            self.save_cfg();
        }
    }

    fn draw_running_programs(&mut self, ui: &mut Ui, w: f32) {
        let pal = self.pal;
        let t = tr(self.lang);
        if self.draw_page_header(ui, w, t.running_title) {
            self.page = Page::Programs;
            return;
        }
        ui.add_space(4.0);
        widgets::paragraph(ui, w - 2.0, t.running_hint, fonts::regular(10.5), pal.text_muted);
        ui.add_space(8.0);
        let items = &self.windowed;
        let existing: HashSet<String> = self.cfg.programs.iter().map(|p| p.file_name().to_ascii_lowercase()).collect();
        let mut add_path: Option<String> = None;
        if items.is_empty() {
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, 56.0), Sense::hover());
            ui.painter().rect(r, CornerRadius::same(10), pal.panel, Stroke::new(1.0_f32, pal.card_border), StrokeKind::Inside);
            let fit = widgets::fit_text(ui.painter(), t.no_running, fonts::regular(11.5), w - 20.0);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, fit, fonts::regular(11.5), pal.text_faint);
        } else {
            let list_h = ((items.len() as f32) * 52.0 - 6.0).clamp(46.0, 290.0);
            ui.allocate_ui_with_layout(Vec2::new(w, list_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(w);
                ScrollArea::vertical().id_salt("running_scroll").max_height(list_h).auto_shrink([false, false]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    for pr in items.iter() {
                        let rw = (ui.available_width() - 8.0).max(120.0);
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(rw, 46.0), Sense::click());
                        let p = ui.painter().clone();
                        let exe_lower = pr.exe.to_ascii_lowercase();
                        let already = existing.contains(&exe_lower);
                        let hovered = resp.hovered() && !already;
                        let bg = if hovered { pal.panel_hover } else { pal.panel };
                        let border = if hovered { pal.accent } else { pal.card_border };
                        p.rect(rect, CornerRadius::same(9), bg, Stroke::new(if hovered { 1.2_f32 } else { 1.0_f32 }, border), StrokeKind::Inside);
                        let name = pr.exe.strip_suffix(".exe").or_else(|| pr.exe.strip_suffix(".EXE")).unwrap_or(&pr.exe);
                        let name_fit = widgets::fit_text(&p, name, fonts::bold(12.5), rw - 24.0 - 92.0);
                        p.text(Pos2::new(rect.left() + 12.0, rect.top() + 15.0), Align2::LEFT_CENTER, name_fit, fonts::bold(12.5), pal.text);
                        if already {
                            let g = p.layout_no_wrap(t.added.to_string(), fonts::regular(10.5), pal.success);
                            let tw = g.size().x;
                            let x = rect.right() - 12.0;
                            p.text(Pos2::new(x, rect.top() + 15.0), Align2::RIGHT_CENTER, t.added, fonts::regular(10.5), pal.success);
                            widgets::paint_icon(&p, Icon::Check, Pos2::new(x - tw - 9.0, rect.top() + 15.0), 11.0, pal.success, bg);
                        } else {
                            p.text(Pos2::new(rect.right() - 12.0, rect.top() + 15.0), Align2::RIGHT_CENTER, t.add, fonts::regular(10.5), if hovered { pal.accent } else { pal.text_muted });
                        }
                        let path_fit = widgets::fit_text(&p, &pr.path, fonts::regular(10.0), rw - 24.0);
                        p.text(Pos2::new(rect.left() + 12.0, rect.top() + 32.0), Align2::LEFT_CENTER, path_fit, fonts::regular(10.0), pal.text_faint);
                        if resp.clicked() && !already {
                            add_path = Some(pr.path.clone());
                        }
                        if !already {
                            let _ = resp.on_hover_cursor(CursorIcon::PointingHand);
                        }
                        ui.add_space(6.0);
                    }
                });
            });
        }
        if let Some(p) = add_path {
            self.add_program_from_path(std::path::Path::new(&p));
            self.procs_at = Instant::now() - Duration::from_secs(10);
        }
        ui.add_space(10.0);
        let bw = (w - 8.0) / 2.0;
        let mut refresh = false;
        let mut ok = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if widgets::outline_button(ui, bw, 38.0, t.refresh, &pal).clicked() {
                refresh = true;
            }
            if widgets::primary_button(ui, bw, 38.0, t.ok, &pal).clicked() {
                ok = true;
            }
        });
        if refresh {
            self.refresh_processes_now();
        }
        if ok {
            self.page = Page::Programs;
        }
    }

    fn draw_about(&mut self, ui: &mut Ui, w: f32) {
        let pal = self.pal;
        let t = tr(self.lang);
        if self.draw_page_header(ui, w, t.about_title) {
            self.page = Page::Main;
            return;
        }
        ui.add_space(10.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 64.0), Sense::hover());
        let logo = Rect::from_center_size(r.center(), Vec2::new(56.0, 56.0));
        ui.painter().rect_filled(logo, CornerRadius::same(14), pal.accent);
        widgets::paint_icon(ui.painter(), Icon::Moon, logo.center(), 34.0, pal.white, pal.accent);
        ui.add_space(6.0);
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::hover());
        ui.painter().text(r.center(), Align2::CENTER_CENTER, "SleepyRust", fonts::bold(17.0), pal.text);
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
        ui.painter().text(r.center(), Align2::CENTER_CENTER, t.about_version, fonts::regular(12.0), pal.text_muted);
        ui.add_space(8.0);
        widgets::paragraph_centered(ui, w, t.about_desc, fonts::regular(11.5), pal.text_muted);
        ui.add_space(10.0);
        for &line in t.about_lines() {
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::hover());
            let p = ui.painter();
            let g = p.layout_no_wrap(line.to_string(), fonts::regular(11.5), pal.text);
            let tw = g.size().x;
            let start_x = ((w - tw - 18.0) / 2.0).max(0.0);
            widgets::paint_icon(p, Icon::Check, Pos2::new(r.left() + start_x + 5.0, r.center().y), 12.0, pal.success, pal.bg);
            p.text(Pos2::new(r.left() + start_x + 18.0, r.center().y), Align2::LEFT_CENTER, line, fonts::regular(11.5), pal.text);
        }
        ui.add_space(14.0);
        if widgets::primary_button(ui, w, 40.0, t.ok, &pal).clicked() {
            self.page = Page::Main;
        }
    }

    fn draw_sections_page(&mut self, ui: &mut Ui, w: f32, title: &str, sections: &[(&'static str, &'static str)]) {
        let pal = self.pal;
        let t = tr(self.lang);
        if self.draw_page_header(ui, w, title) {
            self.page = Page::Main;
            return;
        }
        ui.add_space(10.0);
        for &(head, body) in sections {
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
            ui.painter().text(Pos2::new(r.left() + 1.0, r.center().y), Align2::LEFT_CENTER, head, fonts::bold(12.0), pal.text);
            ui.add_space(2.0);
            widgets::paragraph(ui, w - 4.0, body, fonts::regular(11.0), pal.text_muted);
            ui.add_space(10.0);
        }
        ui.add_space(4.0);
        if widgets::primary_button(ui, w, 40.0, t.ok, &pal).clicked() {
            self.page = Page::Main;
        }
    }

    fn draw_commandline(&mut self, ui: &mut Ui, w: f32) {
        let t = tr(self.lang);
        self.draw_sections_page(ui, w, t.cmdline_title, t.cmdline_sections());
    }

    fn draw_help(&mut self, ui: &mut Ui, w: f32) {
        let t = tr(self.lang);
        self.draw_sections_page(ui, w, t.help_title, t.help_sections());
    }
}

fn time_row(
    ui: &mut Ui,
    w: f32,
    pal: &Palette,
    t: &Tr,
    id: &str,
    label: &str,
    min: &mut u32,
    sec: &mut u32,
    enabled: bool,
    save: &mut bool,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 48.0), Sense::hover());
    let field_w = 64.0;
    let gap = 8.0;
    let sec_x = rect.right() - field_w;
    let min_x = sec_x - gap - field_w;
    {
        let p = ui.painter();
        let lab_col = if enabled { pal.text } else { pal.disabled_text };
        p.text(Pos2::new(rect.left() + 2.0, rect.top() + 31.0), Align2::LEFT_CENTER, label, fonts::regular(13.0), lab_col);
        let cap_col = if enabled { pal.text_muted } else { pal.disabled_text };
        p.text(Pos2::new(min_x + 3.0, rect.top() + 7.0), Align2::LEFT_CENTER, t.min, fonts::regular(10.0), cap_col);
        p.text(Pos2::new(sec_x + 3.0, rect.top() + 7.0), Align2::LEFT_CENTER, t.sec, fonts::regular(10.0), cap_col);
    }
    let min_rect = Rect::from_min_size(Pos2::new(min_x, rect.top() + 15.0), Vec2::new(field_w, 32.0));
    let sec_rect = Rect::from_min_size(Pos2::new(sec_x, rect.top() + 15.0), Vec2::new(field_w, 32.0));
    let r1 = widgets::num_field_at(ui, min_rect, &format!("{}_min", id), min, 4, 9999, 0, pal, enabled, false);
    let r2 = widgets::num_field_at(ui, sec_rect, &format!("{}_sec", id), sec, 2, 59, 0, pal, enabled, true);
    if r1.lost_focus() || r2.lost_focus() {
        *save = true;
    }
}

/// Timer 1 row while Sleep mode runs: the whole row is a reset button for Timer 1.
fn reset_row(ui: &mut Ui, w: f32, pal: &Palette, label: &str, button: &str, tip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 48.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = resp.hovered();
    let p = ui.painter();
    let lab_col = if hovered { pal.accent } else { pal.text };
    p.text(Pos2::new(rect.left() + 2.0, rect.center().y), Align2::LEFT_CENTER, label, fonts::regular(13.0), lab_col);
    let br = Rect::from_min_size(Pos2::new(rect.right() - 124.0, rect.center().y - 16.0), Vec2::new(124.0, 32.0));
    let (bg, fg) = if hovered || resp.is_pointer_button_down_on() {
        (pal.accent, pal.white)
    } else {
        (pal.accent_soft, pal.accent)
    };
    p.rect(br, CornerRadius::same(9), bg, Stroke::new(1.0_f32, pal.accent), StrokeKind::Inside);
    let bfont = fonts::bold(12.5);
    let fit = widgets::fit_text(p, button, bfont.clone(), br.width() - 34.0 - 8.0);
    let tw = p.layout_no_wrap(fit.clone(), bfont.clone(), fg).size().x;
    let start = br.left() + ((br.width() - (20.0 + tw)) / 2.0).max(6.0);
    widgets::paint_icon(p, Icon::Reset, Pos2::new(start + 7.0, br.center().y), 14.0, fg, bg);
    p.text(Pos2::new(start + 20.0, br.center().y), Align2::LEFT_CENTER, fit, bfont, fg);
    resp.on_hover_text(tip).clicked()
}
