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

fn install_crash_hook() {
    std::panic::set_hook(Box::new(|info| {
        let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let thread = std::thread::current().name().unwrap_or("unnamed").to_string();
        let loc = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown".into());
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic payload".to_string()
        };
        let bt = std::backtrace::Backtrace::force_capture();
        let report = format!(
            "==================== SONGFULL CRASH REPORT ====================\n\
             Time:    {ts}\n\
             Version: {}\n\
             Thread:  {thread}\n\
             Where:   {loc}\n\
             Error:   {msg}\n\
             Backtrace:\n{bt}\n\n",
            env!("CARGO_PKG_VERSION")
        );

        let log_path = storage::crash_log_path();
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log_path) {
            use std::io::Write;
            let _ = f.write_all(report.as_bytes());
        }

        // Only show modal dialog if the main UI thread panics (avoid spamming on caught background panics)
        if thread == "main" {
            let _ = rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Songfull — Crash Report")
                .set_description(format!(
                    "Songfull encountered an unexpected error:\n\n{msg}\n({loc})\n\nFull log saved to:\n{}",
                    log_path.display()
                ))
                .show();
        }
    }));
}

fn main() -> eframe::Result<()> {
    install_crash_hook();
    // Ensure data_dir (and migration) runs before GUI init
    let _ = storage::data_dir();

    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Songfull — Guess Your Music")
            .with_inner_size([1180.0, 800.0])
            .with_min_inner_size([860.0, 620.0]),
        ..Default::default()
    };
    let res = eframe::run_native("Songfull", opts, Box::new(|cc| Ok(Box::new(app::SongfullApp::new(cc)))));
    if let Err(ref e) = res {
        storage::log_error("eframe", &e.to_string());
    }
    res
}
