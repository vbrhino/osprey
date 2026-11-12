//! The info messages of a run and the statistics summary they turn into.

use egui::RichText;

use crate::sql::statistics::{StatsSummary, parse_statistics};

use crate::ui::tabs::TabMessage;

use super::{App, ResultsTab};

impl App {
    /// Files the info messages a query reported in the tab that ran it. Statistics the parser reads
    /// bring the tab to the front; the raw lines stay on it either way.
    pub(super) fn file_messages(&mut self, profile_id: i64, query_id: u64, lines: Vec<String>) {
        let active = self.tabs.active().id;
        let Some(tab) = self.tabs.running(profile_id, query_id) else {
            return;
        };
        let on_screen = tab.id == active;
        tab.statistics = parse_statistics(&lines);
        let parsed = tab.statistics.is_some();
        if on_screen && parsed {
            self.tab = ResultsTab::Messages;
        }
    }
}

/// Draws the statistics summary of `lines` when they read as English statistics, then the raw
/// messages.
pub(super) fn show_messages(
    ui: &mut egui::Ui,
    messages: &[TabMessage],
    statistics: Option<&StatsSummary>,
) {
    let raw = |ui: &mut egui::Ui| {
        for message in messages {
            match message {
                TabMessage::Info(text) => {
                    ui.label(RichText::new(text.trim()).monospace());
                }
                TabMessage::RowsAffected(rows) => {
                    ui.label(format!("{rows} rows affected"));
                }
                TabMessage::Error(text) => {
                    ui.colored_label(ui.visuals().error_fg_color, text);
                }
            }
        }
    };
    match statistics {
        Some(summary) => {
            show_summary(ui, summary);
            ui.separator();
            ui.collapsing("Raw messages", raw);
        }
        None => raw(ui),
    }
}

/// One row per table, then the totals.
fn show_summary(ui: &mut egui::Ui, summary: &StatsSummary) {
    egui::Grid::new("statistics_summary")
        .striped(true)
        .show(ui, |ui| {
            for head in [
                "Table",
                "Scans",
                "Logical reads",
                "Physical reads",
                "Read-ahead",
            ] {
                ui.strong(head);
            }
            ui.end_row();
            for table in &summary.tables {
                ui.label(&table.table);
                ui.label(table.scans.to_string());
                ui.label(table.logical_reads.to_string());
                ui.label(table.physical_reads.to_string());
                ui.label(table.read_ahead_reads.to_string());
                ui.end_row();
            }
            ui.strong("Total");
            ui.strong(summary.scans().to_string());
            ui.strong(summary.logical_reads().to_string());
            ui.strong(summary.physical_reads().to_string());
            ui.label("");
            ui.end_row();
        });
    ui.label(format!(
        "CPU {} ms, elapsed {} ms",
        summary.cpu_ms, summary.elapsed_ms
    ));
}
