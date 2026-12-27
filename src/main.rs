#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod i18n;
mod icon;
mod theme;
mod timer;
mod widgets;
mod win;

use app::SleepyRustApp;
use eframe::egui;

fn parse_args() -> (bool, Option<String>) {
    let mut minimized = false;
    let mut profile: Option<String> = None;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--minimized" {
            minimized = true;
        } else if a == "--profile" {
            if i + 1 < args.len() {
                profile = Some(args[i + 1].clone());
                i += 1;
            }
        } else if let Some(rest) = a.strip_prefix("--profile=") {
            if !rest.is_empty() {
                profile = Some(rest.to_string());
            }
        }
        i += 1;
    }
    (minimized, profile)
}

/// Stable ID for one configuration file (absolute path, case-insensitive).
fn instance_id(path: &std::path::Path) -> String {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    };
    let text = abs.to_string_lossy().to_lowercase();
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", h)
}

fn main() -> eframe::Result<()> {
    let (minimized, profile) = parse_args();
    let cfg_path = match profile {
        Some(p) => std::path::PathBuf::from(p),
        None => {
            let p = config::default_config_path();
            config::adopt_legacy(&p);
            p
        }
    };
    // Only one instance per configuration file. A second start shows the running window and exits.
    let id = instance_id(&cfg_path);
    let Some(instance) = win::acquire_instance(&id) else {
        if !minimized {
            win::signal_instance(&id);
        }
        return Ok(());
    };
    let cfg = config::load(&cfg_path);
    let start_hidden = minimized && cfg.show_tray;
    win::start_hidden_wakeups();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("SleepyRust")
        .with_app_id("SleepyRust")
        .with_inner_size([app::WIDTH, 560.0])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_visible(!start_hidden)
        .with_window_level(if cfg.always_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        })
        .with_icon(icon::window_icon());
    if cfg.remember_position {
        if let Some(p) = cfg.win_pos {
            viewport = viewport.with_position([p[0], p[1]]);
        } else if !start_hidden {
            // First start: center the window on the primary screen.
            let (sw, sh) = win::screen_size();
            if sw > 0 && sh > 0 {
                let x = ((sw - 322) / 2).max(0);
                let y = ((sh - 640) / 2).max(0);
                viewport = viewport.with_position([x as f32, y as f32]);
            }
        }
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "SleepyRust",
        options,
        Box::new(move |cc| {
            let app = SleepyRustApp::new(cc, cfg_path, cfg, minimized, instance);
            Ok(Box::new(app))
        }),
    )
}
