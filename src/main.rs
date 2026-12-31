#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod customizations;
mod icons;
mod mentions;
mod provider;
mod scheduler;
mod security;
mod slash_commands;
mod store;
mod terminal;
mod tools;
mod types;
mod ui;
mod updater;

use ui::OrbitApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Orbit")
            .with_inner_size([1360.0, 840.0])
            .with_min_inner_size([900.0, 580.0])
            .with_icon(icons::generate_black_hole_icon_data(64)),
        ..Default::default()
    };

    eframe::run_native(
        "Orbit",
        options,
        Box::new(|cc| Ok(Box::new(OrbitApp::new(cc)))),
    )
}
