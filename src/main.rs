//! Binary entry point: opens the `mssql-ui` window.

use mssql_ui::ui::app::App;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "mssql-ui",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
