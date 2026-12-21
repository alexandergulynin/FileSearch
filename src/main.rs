mod app;
mod models;
mod scanner;
mod ui;

use app::state::AppState;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([850.0, 550.0]),
        ..Default::default()
    };

    eframe::run_native(
        "FileSearch",
        options,
        Box::new(|_cc| Ok(Box::new(AppState::default()))),
    )
}
