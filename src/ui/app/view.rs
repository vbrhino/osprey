//! What a frame draws: the bars, the panels, the dialog, the result sets and the status line.

use egui::RichText;

use crate::db::protocol::Command;
use crate::store::profiles::Profile;
use crate::ui::grid::{column_widths, show_grid};
use crate::ui::plan_view::show_plan;
use crate::ui::profiles::environment_color;
use crate::ui::run_gate::ConfirmKind;
use crate::ui::session::Status;

use super::now_ms;
use super::{App, Asked, ResultsTab};

/// Rows of a result set sampled once for its column widths.
const SAMPLE_ROWS: usize = 200;

/// The narrowest width `column_widths` accepts for a sampled column.
const MIN_SAMPLED_WIDTH: f32 = 40.0;

/// The widest width `column_widths` accepts for a sampled column.
const MAX_SAMPLED_WIDTH: f32 = 400.0;

/// Width of the object tree's panel before the user drags it.
pub(super) const EXPLORER_WIDTH: f32 = 260.0;

/// Width of the query log's panel before the user drags it.
pub(super) const HISTORY_WIDTH: f32 = 320.0;

/// Toggle in the editor bar that lets the next run write on a read-only connection.
pub(super) const OVERRIDE: &str = "Allow writes for next run";

/// Button that asks the DB thread to stop the query it is running.
pub(super) const CANCEL: &str = "Cancel";

/// Tab of the results area that shows the execution plans of the query.
pub(super) const PLAN_TAB: &str = "Plan";

/// What the status line says about a query whose cancel the DB thread has not answered yet.
pub(super) const CANCELLING: &str = "cancelling…";

impl App {
    /// Samples the widths of set `index` on the first frame it has rows and keeps them after that;
    /// a set without rows has nothing to sample and stays without widths.
    pub(super) fn ensure_widths(&mut self, index: usize, char_width: f32) {
        self.widths.resize(self.session.sets.len(), Vec::new());
        if self.session.sets[index].row_count() == 0 || !self.widths[index].is_empty() {
            return;
        }
        self.widths[index] = column_widths(
            &self.session.sets[index],
            SAMPLE_ROWS,
            char_width,
            MIN_SAMPLED_WIDTH,
            MAX_SAMPLED_WIDTH,
        );
    }
    /// The bar of an open connection: the profile it was made from in that environment's colour,
    /// the server line, and the way to close it.
    pub(super) fn show_connection(&mut self, ui: &mut egui::Ui) {
        let Some(server) = self.session.server.as_deref() else {
            ui.label("Not connected");
            return;
        };
        let color = self
            .connected
            .as_ref()
            .map_or(ui.visuals().panel_fill, |profile| {
                environment_color(profile.environment)
            });
        let text = bar_text(color);
        let mut disconnect = false;
        let mut toggle_writes = false;
        let has_database = self.session.context.is_some();
        let writes_confirmed = self.confirm_writes_on();

        egui::Frame::new()
            .fill(color)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(profile) = self.connected.as_ref() {
                        ui.label(RichText::new(profile_label(profile)).color(text).strong());
                        if profile.cfg.read_only {
                            ui.label(RichText::new("READ ONLY").color(text).strong());
                        }
                    }
                    ui.label(RichText::new(server).color(text));
                    if has_database
                        && ui
                            .selectable_label(
                                writes_confirmed,
                                confirm_writes_label(writes_confirmed),
                            )
                            .clicked()
                    {
                        toggle_writes = true;
                    }
                    disconnect = ui.button("Disconnect").clicked();
                });
            });

        if toggle_writes {
            self.toggle_confirm_writes();
        }
        if disconnect {
            self.send(Command::Disconnect);
        }
    }
    /// The bar above the editor: the write override of a read-only connection, and the way to stop
    /// a query that runs, by button or by Esc.
    pub(super) fn show_editor_bar(&mut self, ui: &mut egui::Ui) {
        if self.session.server.is_none() {
            return;
        }
        let read_only = self.read_only();
        ui.horizontal(|ui| {
            if read_only {
                ui.checkbox(&mut self.override_on, OVERRIDE);
            }
            if self.session.is_running() && (ui.button(CANCEL).clicked() || escape_pressed(ui)) {
                self.request_cancel();
            }
        });
    }
    /// The dialog of the request the gate wants asked about: its answer sends that request, or
    /// drops it without a command and without a line in the log.
    pub(super) fn show_confirm(&mut self, ui: &mut egui::Ui) {
        let Some(mut question) = self.confirm.take() else {
            return;
        };
        match question.dialog.show(ui.ctx()) {
            // Only the override lets a write through a gate: a write question confirms a write the
            // connection itself already allows.
            Some(true) => match question.asked {
                Asked::Run => {
                    let allow_write = question.dialog.kind() == ConfirmKind::Override;
                    self.send_run(question.dialog.sql().to_owned(), allow_write);
                }
                Asked::ActualPlan => self.send_explain(question.dialog.sql().to_owned(), true),
            },
            Some(false) => {}
            None => self.confirm = Some(question),
        }
    }
    /// The saved connections, and the attempt one of them asks for; the only way in while no
    /// connection is open.
    pub(super) fn show_connections(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
        egui::Window::new("Connections")
            .collapsible(false)
            .show(ui.ctx(), |ui| action = self.profiles.show(ui));
        if let Some(action) = action {
            self.apply_action(action);
        }
    }
    /// The tree on the left and the query log on the right: both belong to an open connection,
    /// and what either one asked for is carried out before the next panel is laid out.
    pub(super) fn show_panels(&mut self, ui: &mut egui::Ui) {
        if self.session.server.is_none() {
            return;
        }

        let current_db = self
            .session
            .context
            .as_ref()
            .map(|context| context.database.as_str());
        let actions = egui::Panel::left("explorer")
            .resizable(true)
            .default_size(EXPLORER_WIDTH)
            .show(ui, |ui| {
                self.explorer
                    .show(ui, current_db, &self.favorites, &self.confirm_writes)
            })
            .inner;
        for action in actions {
            self.apply_explorer_action(action);
        }

        let action = egui::Panel::right("history")
            .resizable(true)
            .default_size(HISTORY_WIDTH)
            .show(ui, |ui| self.history.show(ui, now_ms()))
            .inner;
        if let Some(action) = action {
            self.apply_history_action(action);
        }
    }
    /// What the latest query gave: a tab per result set and, when the query planned, a `Plan` tab;
    /// the export and copy menus, and below the tabs the grid or the plans that are selected.
    pub(super) fn show_results(&mut self, ui: &mut egui::Ui) {
        if self.session.sets.is_empty() && self.plans.is_empty() {
            return;
        }

        ui.horizontal_wrapped(|ui| {
            for (index, set) in self.session.sets.iter().enumerate() {
                let label = format!("Result {} ({} rows)", index + 1, set.row_count());
                if ui
                    .selectable_label(self.tab == ResultsTab::Set(index), label)
                    .clicked()
                {
                    self.tab = ResultsTab::Set(index);
                }
            }
            if !self.plans.is_empty()
                && ui
                    .selectable_label(self.tab == ResultsTab::Plan, PLAN_TAB)
                    .clicked()
            {
                self.tab = ResultsTab::Plan;
            }
            self.show_result_menus(ui);
        });
        ui.separator();

        match self.tab {
            ResultsTab::Plan => {
                for plan in &self.plans {
                    show_plan(ui, plan);
                }
            }
            ResultsTab::Set(index) => self.show_set(ui, index),
        }
    }
    /// The grid of result set `index`: its widths sampled once, and the cell the viewer shows.
    fn show_set(&mut self, ui: &mut egui::Ui, index: usize) {
        let font_id = egui::TextStyle::Body.resolve(ui.style());
        let char_width = ui.fonts_mut(|fonts| fonts.glyph_width(&font_id, '0'));
        self.ensure_widths(index, char_width);
        self.cell.resize(self.session.sets.len(), None);

        let set = &self.session.sets[index];
        // a grid cell is clicked to be looked at, not selected as text: a selectable label would
        // take the click the grid reads, and copy has its own menu and its own Ctrl+C.
        ui.style_mut().interaction.selectable_labels = false;
        let flat;
        let widths = if self.widths[index].is_empty() {
            flat = vec![MIN_SAMPLED_WIDTH; set.columns().len()];
            &flat
        } else {
            &self.widths[index]
        };
        self.cell[index] = show_grid(ui, set, widths, self.cell[index]);
    }
    /// The status line: why nothing is saved, what a panel could not read or write, why the last
    /// database switch failed, why a plan could not be read, what the last export and copy did, and
    /// what the last query did — the failures in red.
    pub(super) fn show_status(&self, ui: &mut egui::Ui) {
        let color = ui.visuals().error_fg_color;
        for error in self
            .store_error
            .iter()
            .chain(self.history_error.iter())
            .chain(self.favorites_error.iter())
            .chain(self.use_error.iter())
            .chain(self.settings_error.iter())
            .chain(self.definition_error.iter())
            .chain(self.plan_error.iter())
        {
            ui.colored_label(color, error);
        }
        self.show_export_status(ui);

        let failed = matches!(self.session.status, Status::Failed(_));
        let text = if self.cancelling && self.session.is_running() {
            Some(CANCELLING.to_owned())
        } else {
            status_text(&self.session.status)
        };
        match text {
            Some(text) if failed => {
                ui.colored_label(color, text);
            }
            Some(text) => {
                ui.label(text);
            }
            None => {}
        }
    }
}

/// The text colour that stays readable on a bar filled with `color`.
pub(super) fn bar_text(color: egui::Color32) -> egui::Color32 {
    if color.intensity() > 0.5 {
        egui::Color32::BLACK
    } else {
        egui::Color32::WHITE
    }
}

/// How the bar names the connected profile: its folder, its name, its environment.
fn profile_label(profile: &Profile) -> String {
    if profile.folder.is_empty() {
        format!("{} · {}", profile.name, profile.environment.label())
    } else {
        format!(
            "{} / {} · {}",
            profile.folder,
            profile.name,
            profile.environment.label()
        )
    }
}

/// What the status line says about `status`: nothing while no query has run yet.
pub(super) fn status_text(status: &Status) -> Option<String> {
    match status {
        Status::Idle => None,
        Status::Running { rows } => Some(format!("{rows} rows…")),
        Status::Done { rows, elapsed } => {
            let secs = elapsed.as_secs_f64();
            Some(format!("{rows} rows in {secs:.2} s"))
        }
        Status::Failed(message) => Some(message.clone()),
    }
}

/// How the bar names the confirm-before-write setting of the database queries run in.
fn confirm_writes_label(on: bool) -> String {
    format!("Confirm writes: {}", if on { "on" } else { "off" })
}

/// Whether Esc was pressed this frame, taken out of the input so nothing else answers to it.
fn escape_pressed(ui: &egui::Ui) -> bool {
    ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
}
