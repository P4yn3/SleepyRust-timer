mod menu;
mod pages;

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{Context, Key, Rect, ViewportCommand};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::config::{self, Config, ProgramEntry};
use crate::i18n::{tr, Lang};
use crate::theme::{self, palette, Palette};
use crate::timer::{self, Action, Phase, Run, WinPlatform};
use crate::win;

use menu::build_tray_menu;

pub const WIDTH: f32 = 320.0;
const PAD: f32 = 16.0;
const TOP_PAD: f32 = 12.0;
const BOTTOM_PAD: f32 = 14.0;

const MENU_W: f32 = 216.0;
const MENU_PAD: f32 = 5.0;
const MENU_HEADER_H: f32 = 18.0;
const MENU_ITEM_H: f32 = 26.0;
const MENU_DIV_H: f32 = 7.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Main,
    Settings,
    Programs,
    RunningPrograms,
    About,
    CommandLine,
    Help,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Confirm {
    Start,
    Cancel,
    Quit,
}

pub struct SleepyRustApp {
    cfg: Config,
    cfg_path: PathBuf,
    lang: Lang,
    pal: Palette,
    page: Page,
    confirm: Option<Confirm>,
    run: Option<Run>,
    taskbar: win::Taskbar,
    hwnd: isize,
    menu_open: bool,
    menu_btn_rect: Rect,
    running_exes: HashSet<String>,
    windowed: Vec<win::ProcInfo>,
    procs_at: Instant,
    tray: Option<TrayIcon>,
    tray_active: bool,
    tray_lang: Lang,
    tray_tooltip: String,
    start_hidden: bool,
    start_minimized: bool,
    first_frame: bool,
    allow_close: bool,
    tb_state: (i32, u64),
    instance: win::InstanceLock,
}

impl SleepyRustApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        cfg_path: PathBuf,
        cfg: Config,
        start_minimized: bool,
        instance: win::InstanceLock,
    ) -> Self {
        let lang = Lang::from_code(&cfg.language);
        let pal = palette(cfg.dark);
        theme::apply_visuals(&cc.egui_ctx, &pal);
        crate::widgets::setup_fonts(&cc.egui_ctx);
        let tray_enabled = cfg.show_tray;
        Self {
            lang,
            pal,
            cfg_path,
            cfg,
            page: Page::Main,
            confirm: None,
            run: None,
            taskbar: win::Taskbar::new(),
            hwnd: 0,
            menu_open: false,
            menu_btn_rect: Rect::NOTHING,
            running_exes: HashSet::new(),
            windowed: Vec::new(),
            procs_at: Instant::now() - Duration::from_secs(100),
            tray: None,
            tray_active: false,
            tray_lang: lang,
            tray_tooltip: String::new(),
            start_hidden: start_minimized && tray_enabled,
            start_minimized: start_minimized && !tray_enabled,
            first_frame: true,
            allow_close: false,
            tb_state: (0, 0),
            instance,
        }
    }

    fn save_cfg(&self) {
        config::save(&self.cfg_path, &self.cfg);
    }

    fn current_action(&self) -> Action {
        Action::from_key(&self.cfg.action)
    }

    fn t1_duration(&self, action: Action) -> Duration {
        match action {
            Action::Shutdown => timer::dur_from(self.cfg.shutdown_min, self.cfg.shutdown_sec),
            _ => timer::dur_from(self.cfg.sleep1_min, self.cfg.sleep1_sec),
        }
    }

    fn t2_duration(&self) -> Duration {
        timer::dur_from(self.cfg.sleep2_min, self.cfg.sleep2_sec)
    }

    fn reoff_duration(&self) -> Duration {
        let mins: u32 = match self.cfg.reoff {
            config::Reoff::One => 1,
            config::Reoff::Two => 2,
            config::Reoff::Five => 5,
            config::Reoff::Custom => self.cfg.reoff_custom.clamp(1, 9999),
        };
        Duration::from_secs(mins as u64 * 60)
    }

    fn can_start(&self) -> bool {
        let a = self.current_action();
        if self.t1_duration(a).is_zero() {
            return false;
        }
        if a == Action::Sleep && self.t2_duration().is_zero() {
            return false;
        }
        true
    }

    fn start_run(&mut self) {
        let action = self.current_action();
        if !self.can_start() {
            return;
        }
        let now = Instant::now();
        let t1 = self.t1_duration(action);
        let t2 = if action == Action::Sleep { self.t2_duration() } else { Duration::ZERO };
        let reoff = if action == Action::Sleep { Some(self.reoff_duration()) } else { None };
        self.run = Some(Run::new(action, now, t1, t2, reoff));
        self.confirm = None;
        self.page = Page::Main;
        self.save_cfg();
    }

    /// Restarts Timer 1 of a running Sleep mode run. Timer 2 is not changed.
    fn restart_run_t1(&mut self) {
        if let Some(run) = self.run.as_mut() {
            if run.action == Action::Sleep {
                run.restart_t1(Instant::now());
            }
        }
    }

    fn abort_run(&mut self) {
        if let Some(run) = self.run.take() {
            run.cancel();
        }
        self.confirm = None;
    }

    fn finish_run(&mut self) {
        if let Some(run) = self.run.take() {
            run.cancel();
        }
        if self.confirm == Some(Confirm::Cancel) {
            self.confirm = None;
        }
    }

    fn status_of(&self, run: &Run) -> (String, f32) {
        let t = tr(self.lang);
        let (rem, frac) = run.progress(Instant::now());
        let text = match run.phase {
            Phase::Timer1 => match run.action {
                Action::Shutdown => t.countdown_running(&timer::fmt_remaining(rem)),
                Action::Sleep => t.timer1_running(&timer::fmt_remaining(rem)),
                Action::Screen => t.timer_running(&timer::fmt_remaining(rem)),
            },
            Phase::Closing => t.closing_programs.to_string(),
            Phase::Timer2 => {
                if run.screen_off {
                    t.screen_off_wakes.to_string()
                } else {
                    t.timer2_running(&timer::fmt_remaining(rem))
                }
            }
        };
        (text, frac)
    }

    fn tray_tip(&self) -> String {
        if let Some(run) = &self.run {
            let (text, _) = self.status_of(run);
            format!("SleepyRust – {}", text)
        } else {
            tr(self.lang).tray_tip_idle.to_string()
        }
    }

    fn create_tray(&mut self) {
        if self.tray.is_some() {
            return;
        }
        let menu = build_tray_menu(self.run.is_some(), self.lang);
        let mut b = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_title("SleepyRust")
            .with_tooltip(self.tray_tip());
        let (rgba, w, h) = crate::icon::tray_icon();
        if let Ok(icon) = tray_icon::Icon::from_rgba(rgba, w, h) {
            b = b.with_icon(icon);
        }
        match b.build() {
            Ok(t) => {
                self.tray_active = self.run.is_some();
                self.tray_lang = self.lang;
                self.tray_tooltip = self.tray_tip();
                self.tray = Some(t);
            }
            Err(_) => {
                self.tray = None;
            }
        }
    }

    fn sync_tray(&mut self, ctx: &Context) {
        if self.cfg.show_tray {
            if self.tray.is_none() {
                self.create_tray();
                if self.tray.is_none() && self.start_hidden {
                    self.start_hidden = false;
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                }
            }
        } else if self.tray.is_some() {
            self.tray = None;
        }
        let active = self.run.is_some();
        let tip = self.tray_tip();
        if let Some(tray) = &self.tray {
            if active != self.tray_active || self.tray_lang != self.lang {
                self.tray_active = active;
                self.tray_lang = self.lang;
                let _ = tray.set_menu(Some(Box::new(build_tray_menu(active, self.lang))));
            }
            if tip != self.tray_tooltip {
                let _ = tray.set_tooltip(Some(tip.as_str()));
            }
        }
        self.tray_tooltip = tip;
    }

    fn show_window(&mut self, ctx: &Context) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        if self.hwnd != 0 {
            win::force_foreground(self.hwnd);
        }
        ctx.request_repaint();
    }

    fn hide_to_tray(&mut self, ctx: &Context) {
        self.persist_position(ctx);
        self.save_cfg();
        self.menu_open = false;
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    }

    fn persist_position(&mut self, ctx: &Context) {
        if self.cfg.remember_position {
            if let Some(r) = ctx.input(|i| i.viewport().outer_rect) {
                self.cfg.win_pos = Some([r.min.x, r.min.y]);
            }
        } else {
            self.cfg.win_pos = None;
        }
    }

    fn quit_now(&mut self, ctx: &Context) {
        self.persist_position(ctx);
        self.save_cfg();
        self.allow_close = true;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn poll_tray(&mut self, ctx: &Context) {
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            match ev {
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => {
                    self.show_window(ctx)
                }
                TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => self.show_window(ctx),
                _ => {}
            }
        }
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            match ev.id.0.as_str() {
                "open" => self.show_window(ctx),
                "cancel" => self.tray_cancel(ctx),
                "quit" => self.tray_quit(ctx),
                _ => {}
            }
        }
    }

    fn tray_cancel(&mut self, ctx: &Context) {
        if self.run.is_none() {
            return;
        }
        if self.cfg.confirm_cancel {
            self.show_window(ctx);
            self.page = Page::Main;
            self.menu_open = false;
            self.confirm = Some(Confirm::Cancel);
        } else {
            self.abort_run();
        }
    }

    fn tray_quit(&mut self, ctx: &Context) {
        if self.run.is_some() {
            self.show_window(ctx);
            self.confirm = Some(Confirm::Quit);
        } else {
            self.quit_now(ctx);
        }
    }

    fn handle_close(&mut self, ctx: &Context) {
        if !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if self.allow_close {
            self.persist_position(ctx);
            self.save_cfg();
            return;
        }
        ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        if self.cfg.minimize_to_tray && self.tray.is_some() {
            self.hide_to_tray(ctx);
        } else if self.run.is_some() {
            self.menu_open = false;
            self.confirm = Some(Confirm::Quit);
            self.show_window(ctx);
        } else {
            self.allow_close = true;
            self.persist_position(ctx);
            self.save_cfg();
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn tick(&mut self) {
        let Some(run) = self.run.as_mut() else { return };
        let pausing = self.confirm == Some(Confirm::Cancel);
        let entries: Vec<(String, bool)> = if run.action != Action::Shutdown && run.phase == Phase::Timer1 {
            self.cfg
                .programs
                .iter()
                .filter(|p| p.enabled)
                .map(|p| (p.file_name(), p.kill_now))
                .collect()
        } else {
            Vec::new()
        };
        if run.tick(Instant::now(), pausing, &entries, &mut WinPlatform) {
            self.finish_run();
        }
    }

    fn update_taskbar(&mut self) {
        let active = self.run.as_ref().map(|r| {
            let (_, f) = self.status_of(r);
            (f.clamp(0.0, 1.0) * 1000.0).round() as u64
        });
        match active {
            Some(pm) => {
                if self.tb_state.0 != 2 || self.tb_state.1 != pm {
                    if self.hwnd != 0 {
                        self.taskbar.set_progress(self.hwnd, pm, 1000);
                    }
                    self.tb_state = (2, pm);
                }
            }
            None => {
                if self.tb_state.0 != 0 {
                    if self.hwnd != 0 {
                        self.taskbar.clear(self.hwnd);
                    }
                    self.tb_state = (0, 0);
                }
            }
        }
    }

    fn refresh_processes_now(&mut self) {
        self.running_exes = win::running_exe_set();
        self.windowed = win::list_windowed_processes();
        self.procs_at = Instant::now();
    }

    fn refresh_processes_periodic(&mut self) {
        self.running_exes = win::running_exe_set();
        if self.page == Page::RunningPrograms {
            self.windowed = win::list_windowed_processes();
        }
        self.procs_at = Instant::now();
    }

    fn add_program_from_path(&mut self, path: &std::path::Path) {
        let pstr = path.to_string_lossy().to_string();
        let fname = config::exe_file_name(&pstr).to_ascii_lowercase();
        if fname.is_empty() {
            return;
        }
        if self.cfg.programs.iter().any(|p| p.file_name().to_ascii_lowercase() == fname) {
            return;
        }
        self.cfg.programs.push(ProgramEntry {
            name: config::exe_file_name(&pstr),
            path: pstr,
            enabled: true,
            kill_now: false,
        });
        self.save_cfg();
    }

    fn set_dark(&mut self, ctx: &Context, dark: bool) {
        if self.cfg.dark == dark {
            return;
        }
        self.cfg.dark = dark;
        self.pal = palette(dark);
        theme::apply_visuals(ctx, &self.pal);
        self.save_cfg();
    }

    fn set_lang(&mut self, l: Lang) {
        self.lang = l;
        self.cfg.language = l.code().to_string();
        self.save_cfg();
    }

    fn open_folder(&self, path: PathBuf) {
        let _ = std::fs::create_dir_all(&path);
        let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
    }

    fn open_autostart(&self) {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let p = PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Startup");
            self.open_folder(p);
        }
    }
}

impl eframe::App for SleepyRustApp {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        if self.hwnd == 0 {
            if let Ok(h) = frame.window_handle() {
                if let RawWindowHandle::Win32(w) = h.as_raw() {
                    self.hwnd = w.hwnd.get() as isize;
                }
            }
        }
        if self.first_frame {
            self.first_frame = false;
            if self.start_hidden {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            } else if self.start_minimized {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }
        }
        self.poll_tray(ctx);
        if self.instance.take_show_request() {
            self.show_window(ctx);
        }
        self.handle_close(ctx);
        self.tick();
        let need_procs = self.page == Page::Programs || self.page == Page::RunningPrograms;
        if need_procs && self.procs_at.elapsed() >= Duration::from_millis(1000) {
            self.refresh_processes_periodic();
        }
        self.sync_tray(ctx);
        if self.menu_open && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.menu_open = false;
        }
        self.draw(ctx);
        self.update_taskbar();
        // Logic runs in update() with a repaint about every 250 ms.
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}
