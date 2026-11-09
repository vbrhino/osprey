//! Binary entry point: opens the empty `mssql-ui` window.

fn main() -> eframe::Result {
    eframe::run_native(
        "mssql-ui",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(Blank))),
    )
}

/// Placeholder app, replaced by `ui::app::App` when the real UI lands.
struct Blank;

impl eframe::App for Blank {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |_ui| {});
    }
}
