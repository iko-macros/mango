#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod library;
mod player;
mod settings;
mod theme;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("music-player")
            .with_inner_size([1100.0, 700.0])
            .with_min_inner_size([780.0, 500.0]),
        ..Default::default()
    };

    eframe::run_native(
        "music-player",
        options,
        Box::new(|cc| Ok(Box::new(app::MusicPlayerApp::new(cc)))),
    )
}
