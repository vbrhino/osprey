//! Binary entry point: opens the `mssql-ui` window.

use mssql_ui::ui::app::App;

const ICON_PNG: &[u8] = include_bytes!("../assets/icon/icon-256.png");

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("mssql-ui")
        .with_inner_size([1200.0, 800.0]);
    match eframe::icon_data::from_png_bytes(ICON_PNG) {
        Ok(icon) => viewport = viewport.with_icon(icon),
        Err(err) => eprintln!("window icon not loaded: {err}"),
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

#[cfg(test)]
mod tests {
    use super::ICON_PNG;

    // A corrupted or replaced icon file would ship an iconless window with every check green.
    #[test]
    fn embedded_icon_decodes_at_256_px() {
        let icon = eframe::icon_data::from_png_bytes(ICON_PNG).unwrap();
        assert_eq!((icon.width, icon.height), (256, 256));
    }
}
