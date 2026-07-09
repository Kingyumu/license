#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod domain;
mod license_handler;
mod power_result_handler;
mod resources;

use app::App;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([680.0, 545.0])
            .with_min_inner_size([680.0, 545.0])
            .with_title("Jetbrains Licenses"),
        ..Default::default()
    };

    eframe::run_native(
        "Jetbrains Licenses",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
