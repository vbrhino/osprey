//! Binary entry point: opens the `mssql-ui` window.

use mssql_ui::ui::app::App;

const ICON_PNG: &[u8] = include_bytes!("../assets/icon/icon-256.png");

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("mssql-ui")
        .with_inner_size([1200.0, 800.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(ICON_PNG) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "mssql-ui",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
