//! App icon decoded from embedded PNG files (assets/icon-64.png and assets/icon-32.png).

use eframe::egui::IconData;
use eframe::icon_data::from_png_bytes;

const ICON_64_PNG: &[u8] = include_bytes!("../assets/icon-64.png");
const ICON_32_PNG: &[u8] = include_bytes!("../assets/icon-32.png");

/// 64x64 window icon.
pub fn window_icon() -> IconData {
    from_png_bytes(ICON_64_PNG).expect("embedded window icon is a valid PNG")
}

/// 32x32 tray icon: RGBA pixels and size.
pub fn tray_icon() -> (Vec<u8>, u32, u32) {
    let d = from_png_bytes(ICON_32_PNG).expect("embedded tray icon is a valid PNG");
    (d.rgba, d.width, d.height)
}
