//! Zuujis Learn on macOS, Windows and Linux.

// No console window behind the app on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui;

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_app_id("com.zuujis.learn")
        .with_title("Zuujis Learn")
        .with_inner_size([620.0, 760.0])
        .with_min_inner_size([360.0, 480.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../../../web/icon-512.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Zuujis Learn", options, Box::new(|cc| Ok(Box::new(learn_ui::LearnApp::new(cc)))))
}
