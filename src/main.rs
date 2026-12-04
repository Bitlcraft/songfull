#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod emoji;
mod game;
mod i18n;
mod images;
mod minigames;
mod model;
mod net;
mod party;
mod providers;
mod resolver;
mod storage;
mod ui;
mod util;

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Songfull — Guess Your Music")
            .with_inner_size([1180.0, 800.0])
            .with_min_inner_size([860.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native("Songfull", opts, Box::new(|cc| Ok(Box::new(app::SongfullApp::new(cc)))))
}
