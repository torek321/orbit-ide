#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod icons;
mod provider;
mod skills;
mod store;
mod tools;
mod types;
mod ui;

use ui::OrbitApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Orbit")
            .with_inner_size([1320.0, 820.0])
            .with_min_inner_size([860.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Orbit",
        options,
        Box::new(|cc| Ok(Box::new(OrbitApp::new(cc)))),
    )
}
