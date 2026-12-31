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
            .with_title("Orbit IDE — Native Rust Agentic Workspace")
            .with_inner_size([1360.0, 840.0])
            .with_min_inner_size([920.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Orbit IDE",
        options,
        Box::new(|cc| Ok(Box::new(OrbitApp::new(cc)))),
    )
}
