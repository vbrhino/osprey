//! Comparing plans: the plans of the tab on screen against those of another tab or a file.

use crate::model::plan::Plan;
use crate::ui::plan_view::show_compare;

use super::App;
use super::plan_file::{plans_in, read_plans};

/// Menu above the plans that picks what they are compared with.
pub(super) const COMPARE: &str = "Compare with…";

/// Entry of the compare menu that picks a plan file.
pub(super) const COMPARE_FILE: &str = "File…";

/// Button above a comparison that closes it.
pub(super) const CLOSE_COMPARE: &str = "Close comparison";

/// Two sets of plans, each with the name it is shown under.
pub(super) struct Compare {
    /// The tab the plans on the left came from.
    pub(super) left: (String, Vec<Plan>),
    /// The tab or file the plans on the right came from.
    pub(super) right: (String, Vec<Plan>),
}

impl App {
    /// The compare menu: every other tab that holds plans, and a plan file.
    pub(super) fn show_compare_menu(&mut self, ui: &mut egui::Ui) {
        let active = self.tabs.active().id;
        let titles: Vec<String> = self.tabs.saved().into_iter().map(|tab| tab.title).collect();
        let others: Vec<(u64, String)> = self
            .tabs
            .ids()
            .zip(titles)
            .filter(|(id, _)| *id != active)
            .filter(|(id, _)| {
                self.plan_files
                    .documents
                    .get(id)
                    .is_some_and(|documents| !documents.is_empty())
            })
            .collect();
        let mut picked_tab = None;
        let mut picked_file = false;
        ui.menu_button(COMPARE, |ui| {
            for (id, title) in &others {
                if ui.button(title).clicked() {
                    ui.close();
                    picked_tab = Some((*id, title.clone()));
                }
            }
            if ui.button(COMPARE_FILE).clicked() {
                ui.close();
                picked_file = true;
            }
        });
        if let Some((id, title)) = picked_tab {
            self.compare_with_tab(id, title);
        }
        if picked_file {
            self.compare_with_file();
        }
    }

    /// Compares the plans on screen with those of tab `id`, shown as `title`.
    pub(super) fn compare_with_tab(&mut self, id: u64, title: String) {
        let right = self
            .plan_files
            .documents
            .get(&id)
            .map(|documents| plans_in(documents))
            .unwrap_or_default();
        self.start_compare(title, right);
    }

    /// Asks for a plan file and compares the plans on screen with it. A file that cannot be read
    /// says why in the status line and leaves the plans as they were.
    pub(super) fn compare_with_file(&mut self) {
        if let Some(path) = (self.plan_files.dialog.open_file)() {
            self.compare_with_path(&path);
        }
    }

    /// Compares the plans on screen with the plan file at `path`.
    pub(super) fn compare_with_path(&mut self, path: &std::path::Path) {
        let name = path.file_name().map_or_else(
            || "plan".to_owned(),
            |name| name.to_string_lossy().into_owned(),
        );
        match read_plans(path) {
            Ok((_, plans)) => self.start_compare(name, plans),
            Err(message) => {
                self.plan_error = Some(format!("{name} is not a readable plan: {message}"));
            }
        }
    }

    /// Opens a comparison of the plans on screen against `right`.
    fn start_compare(&mut self, title: String, right: Vec<Plan>) {
        let tab = self.tabs.active();
        let left = (tab.title.clone(), tab.plans.clone());
        self.plan_error = None;
        self.plan_compare = Some(Compare {
            left,
            right: (title, right),
        });
    }

    /// Draws the open comparison: the statements of both sides in pairs, in order.
    pub(super) fn show_compare(&mut self, ui: &mut egui::Ui) {
        let Some(compare) = &self.plan_compare else {
            return;
        };
        if ui.button(CLOSE_COMPARE).clicked() {
            self.plan_compare = None;
            return;
        }
        let names = [compare.left.0.as_str(), compare.right.0.as_str()];
        let (on_left, on_right) = (compare.left.1.len(), compare.right.1.len());
        if on_left != on_right {
            ui.label(format!(
                "{on_left} statements against {on_right}: only the first {} are compared",
                on_left.min(on_right)
            ));
        }
        for (left, right) in compare.left.1.iter().zip(&compare.right.1) {
            ui.separator();
            let first_line = left.statement.lines().next().unwrap_or_default();
            ui.label(egui::RichText::new(first_line).monospace());
            show_compare(ui, left, right, names);
        }
    }
}
