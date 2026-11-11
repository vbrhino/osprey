//! Drawing the details of a table: columns, indexes, keys, triggers and size.

use crate::db::catalog::{ForeignKey, TableDetails};

/// What the details view of a table tab holds.
#[derive(Debug, PartialEq)]
pub enum Details {
    /// Asked for under this request id, not answered yet.
    Loading(u64),
    /// The server's answer.
    Ready(Box<TableDetails>),
    /// Why the server gave none.
    Failed(String),
}

/// Draws the details of one table, one section after another.
pub fn show_details(ui: &mut egui::Ui, details: &TableDetails) {
    egui::ScrollArea::both().show(ui, |ui| {
        show_size(ui, details);
        ui.separator();
        ui.strong("Columns");
        egui::Grid::new("details columns")
            .striped(true)
            .show(ui, |ui| {
                for header in ["Name", "Type", "Default", "Identity"] {
                    ui.strong(header);
                }
                ui.end_row();
                for column in &details.columns {
                    ui.label(&column.name);
                    ui.label(&column.type_detail);
                    ui.label(&column.default);
                    ui.label(if column.identity { "identity" } else { "" });
                    ui.end_row();
                }
            });
        ui.separator();
        ui.strong("Indexes");
        egui::Grid::new("details indexes")
            .striped(true)
            .show(ui, |ui| {
                for header in ["Name", "Kind", "Keys", "Includes", "Filter"] {
                    ui.strong(header);
                }
                ui.end_row();
                for index in &details.indexes {
                    ui.label(index_label(&index.name, index.unique, index.primary_key));
                    ui.label(&index.kind);
                    ui.label(index.keys.join(", "));
                    ui.label(index.includes.join(", "));
                    ui.label(&index.filter);
                    ui.end_row();
                }
            });
        show_keys(ui, "References", &details.references);
        show_keys(ui, "Referenced by", &details.referenced_by);
        ui.separator();
        ui.strong("Triggers");
        for trigger in &details.triggers {
            ui.label(trigger);
        }
    });
}

/// The row count and the megabytes of data and indexes, each where the server told it.
fn show_size(ui: &mut egui::Ui, details: &TableDetails) {
    let size = &details.size;
    ui.horizontal(|ui| {
        ui.label(format!("Rows: {}", count_text(size.rows)));
        ui.label(format!("Data: {}", megabytes_text(size.data_mb)));
        ui.label(format!("Indexes: {}", megabytes_text(size.index_mb)));
    });
}

/// One section of foreign keys, every column pair of a key on its own line.
fn show_keys(ui: &mut egui::Ui, title: &str, keys: &[ForeignKey]) {
    ui.separator();
    ui.strong(title);
    for key in keys {
        ui.label(format!("{} → {}", key.name, key.table));
        for (here, there) in &key.pairs {
            ui.label(format!("    {here} = {there}"));
        }
    }
}

/// An index name with `PK` or `unique` after it where the index is one.
fn index_label(name: &str, unique: bool, primary_key: bool) -> String {
    match (primary_key, unique) {
        (true, _) => format!("{name} (PK)"),
        (false, true) => format!("{name} (unique)"),
        (false, false) => name.to_owned(),
    }
}

/// A row count, or a dash where the server gave none.
fn count_text(rows: Option<u64>) -> String {
    rows.map_or_else(|| "–".to_owned(), |rows| rows.to_string())
}

/// Megabytes with two decimals, or a dash where the server gave none.
fn megabytes_text(mb: Option<f64>) -> String {
    mb.map_or_else(|| "–".to_owned(), |mb| format!("{mb:.2} MB"))
}
