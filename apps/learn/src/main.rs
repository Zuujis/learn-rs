//! Zuujis Learn on macOS, Windows and Linux. `--lessons FOLDER` opens the subject folders in FOLDER, as their authors
//! write them, instead of the published lessons, so a lesson can be seen before it is pushed.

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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let source = match args.as_slice() {
        [flag, folder] if flag == "--lessons" => learn_ui::Source::Folder(folder.into()),
        _ => learn_ui::Source::published(),
    };
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    let app = Box::new(move |cc: &eframe::CreationContext<'_>| {
        Ok(Box::new(learn_ui::LearnApp::with_source(cc, source)) as Box<dyn eframe::App>)
    });
    eframe::run_native("Zuujis Learn", options, app)
}
