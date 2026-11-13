//! The dialogs that export connection profiles to a file and import them from one.

use std::collections::BTreeSet;
use std::fmt;

use zeroize::Zeroizing;

use crate::store::profiles::Profile;
use crate::store::transfer::{Bundle, Choice, Status};
use crate::ui::profiles::grouped;
use crate::ui::welcome::password_field;

/// The title of the export dialog.
pub(crate) const EXPORT_TITLE: &str = "Export profiles";

/// The title of the import dialog.
pub(crate) const IMPORT_TITLE: &str = "Import profiles";

/// The checkbox that seals the passwords into the file.
pub(crate) const INCLUDE_PASSWORDS: &str = "Include passwords (encrypted)";

/// The field of the export password.
pub(crate) const EXPORT_PASSWORD: &str = "Export password";

/// The field that repeats the export password.
pub(crate) const REPEAT_PASSWORD: &str = "Repeat export password";

/// The button that writes the file.
pub(crate) const EXPORT: &str = "Export";

/// The button that opens the sealed passwords of a file.
pub(crate) const OPEN: &str = "Open";

/// The button that saves the previewed profiles.
pub(crate) const IMPORT: &str = "Import";

/// The button that closes a dialog without doing anything.
pub(crate) const CANCEL: &str = "Cancel";

/// Said when the two export passwords differ.
pub(crate) const MISMATCH: &str = "The two export passwords differ.";

/// Said when the export password is empty.
pub(crate) const EMPTY_PASSWORD: &str = "Type an export password.";

/// Said when the export has no profile picked.
pub(crate) const NONE_PICKED: &str = "Pick at least one profile.";

/// The line a dialog shows while the export password is worked on.
const WORKING: &str = "Working on the export password…";

/// What the user did with the export dialog in this frame.
pub(crate) enum ExportAction {
    /// Write these profiles; with an export password, their passwords sealed with it.
    Export {
        /// The picked profiles.
        ids: Vec<i64>,
        /// The export password, when passwords go along.
        password: Option<Zeroizing<String>>,
    },
    /// Close the dialog.
    Cancel,
}

/// The export dialog: which profiles go, and whether their passwords go along.
pub(crate) struct ExportDialog {
    picked: BTreeSet<i64>,
    include_passwords: bool,
    password: Zeroizing<String>,
    repeat: Zeroizing<String>,
    /// Why the last try did not export.
    error: Option<String>,
}

impl fmt::Debug for ExportDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExportDialog")
            .field("picked", &self.picked)
            .field("include_passwords", &self.include_passwords)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

impl ExportDialog {
    /// The dialog with `picked` checked.
    pub(crate) fn new(picked: impl IntoIterator<Item = i64>) -> Self {
        Self {
            picked: picked.into_iter().collect(),
            include_passwords: false,
            password: Zeroizing::new(String::new()),
            repeat: Zeroizing::new(String::new()),
            error: None,
        }
    }

    /// Shows why the export failed.
    pub(crate) fn fail(&mut self, error: String) {
        self.error = Some(error);
    }

    /// Draws the dialog over `profiles`, its buttons off while `busy`; the answer once the user
    /// exported or cancelled.
    pub(crate) fn show(
        &mut self,
        ctx: &egui::Context,
        profiles: &[Profile],
        busy: bool,
    ) -> Option<ExportAction> {
        let modal = egui::Modal::new(egui::Id::unique("profiles-export")).show(ctx, |ui| {
            ui.heading(EXPORT_TITLE);
            if busy {
                working(ui);
                return None;
            }
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| self.checklist(ui, profiles));
            ui.checkbox(&mut self.include_passwords, INCLUDE_PASSWORDS);
            if self.include_passwords {
                password_field(ui, EXPORT_PASSWORD, &mut self.password);
                password_field(ui, REPEAT_PASSWORD, &mut self.repeat);
            }
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.horizontal(|ui| {
                if ui.button(EXPORT).clicked() {
                    return self.take();
                }
                ui.button(CANCEL).clicked().then_some(ExportAction::Cancel)
            })
            .inner
        });
        if modal.inner.is_some() {
            return modal.inner;
        }
        (modal.should_close() && !busy).then_some(ExportAction::Cancel)
    }

    /// A checkbox per folder, which picks all its profiles, and one per profile.
    fn checklist(&mut self, ui: &mut egui::Ui, profiles: &[Profile]) {
        for (folder, members) in grouped(profiles) {
            let ids: Vec<i64> = members.iter().filter_map(|profile| profile.id).collect();
            let mut all = ids.iter().all(|id| self.picked.contains(id));
            if ui.checkbox(&mut all, folder).changed() {
                for id in &ids {
                    if all {
                        self.picked.insert(*id);
                    } else {
                        self.picked.remove(id);
                    }
                }
            }
            ui.indent(("export-folder", folder), |ui| {
                for profile in members {
                    let Some(id) = profile.id else { continue };
                    let mut on = self.picked.contains(&id);
                    let label = format!("{} ({})", profile.name, profile.environment.label());
                    if ui.checkbox(&mut on, label).changed() {
                        if on {
                            self.picked.insert(id);
                        } else {
                            self.picked.remove(&id);
                        }
                    }
                }
            });
        }
    }

    /// The picked profiles and the export password, when they are acceptable; else the error says
    /// why not.
    fn take(&mut self) -> Option<ExportAction> {
        let problem = if self.picked.is_empty() {
            Some(NONE_PICKED)
        } else if !self.include_passwords {
            None
        } else if self.password.is_empty() {
            Some(EMPTY_PASSWORD)
        } else if *self.password != *self.repeat {
            Some(MISMATCH)
        } else {
            None
        };
        if let Some(problem) = problem {
            self.error = Some(problem.to_owned());
            return None;
        }
        self.error = None;
        let password = self.include_passwords.then(|| {
            self.repeat = Zeroizing::new(String::new());
            std::mem::replace(&mut self.password, Zeroizing::new(String::new()))
        });
        Some(ExportAction::Export {
            ids: self.picked.iter().copied().collect(),
            password,
        })
    }
}

/// What the user did with the import dialog in this frame.
pub(crate) enum ImportAction {
    /// Open the sealed passwords with this export password.
    Unseal(Zeroizing<String>),
    /// Save the profiles by the choices made.
    Import,
    /// Close the dialog; nothing is saved.
    Cancel,
}

/// The import dialog: the export password of a file with passwords, then a preview of its profiles
/// with a choice for each one whose name exists.
pub(crate) struct ImportDialog {
    /// The profiles of the file.
    pub(crate) bundle: Bundle,
    /// The file name, as the dialog names it.
    file: String,
    password: Zeroizing<String>,
    /// Why the last try failed.
    error: Option<String>,
    /// Per profile of the file, whether it is new here and what the import does with it; None
    /// until the passwords are open.
    rows: Option<Vec<(Status, Choice)>>,
}

impl fmt::Debug for ImportDialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImportDialog")
            .field("bundle", &self.bundle)
            .field("file", &self.file)
            .field("error", &self.error)
            .field("rows", &self.rows)
            .finish_non_exhaustive()
    }
}

impl ImportDialog {
    /// The dialog over `bundle`, read from the file named `file`.
    pub(crate) fn new(file: String, bundle: Bundle) -> Self {
        Self {
            bundle,
            file,
            password: Zeroizing::new(String::new()),
            error: None,
            rows: None,
        }
    }

    /// Shows why the last try failed, with the password field empty for the next one.
    pub(crate) fn fail(&mut self, error: String) {
        self.password = Zeroizing::new(String::new());
        self.error = Some(error);
    }

    /// Shows the preview: per profile whether it is new, each with the choice it starts with.
    pub(crate) fn preview(&mut self, statuses: Vec<Status>) {
        self.error = None;
        self.rows = Some(
            statuses
                .into_iter()
                .map(|status| (status, Choice::default_for(status)))
                .collect(),
        );
    }

    /// The choice per profile of the file; empty before the preview.
    pub(crate) fn choices(&self) -> Vec<Choice> {
        self.rows
            .iter()
            .flatten()
            .map(|(_, choice)| *choice)
            .collect()
    }

    /// Draws the dialog, its buttons off while `busy`; the answer once the user acted.
    pub(crate) fn show(&mut self, ctx: &egui::Context, busy: bool) -> Option<ImportAction> {
        let modal = egui::Modal::new(egui::Id::unique("profiles-import")).show(ctx, |ui| {
            ui.heading(IMPORT_TITLE);
            ui.label(&self.file);
            if busy {
                working(ui);
                return None;
            }
            let asked = if self.rows.is_some() {
                self.preview_rows(ui)
            } else {
                self.password_question(ui)
            };
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            asked
        });
        if modal.inner.is_some() {
            return modal.inner;
        }
        (modal.should_close() && !busy).then_some(ImportAction::Cancel)
    }

    /// The export password of a file with passwords.
    fn password_question(&mut self, ui: &mut egui::Ui) -> Option<ImportAction> {
        ui.label("The file holds passwords sealed with an export password.");
        let field = password_field(ui, EXPORT_PASSWORD, &mut self.password);
        let enter = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            if (ui.button(OPEN).clicked() || enter) && !self.password.is_empty() {
                let password = std::mem::replace(&mut self.password, Zeroizing::new(String::new()));
                return Some(ImportAction::Unseal(password));
            }
            ui.button(CANCEL).clicked().then_some(ImportAction::Cancel)
        })
        .inner
    }

    /// Per profile: its name, whether it is new, whether a password comes along, and for an
    /// existing name the choice.
    fn preview_rows(&mut self, ui: &mut egui::Ui) -> Option<ImportAction> {
        let entries = &self.bundle.entries;
        let rows = self.rows.get_or_insert_with(Vec::new);
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| {
                egui::Grid::new("import-preview")
                    .striped(true)
                    .show(ui, |ui| {
                        for (index, (entry, (status, choice))) in
                            entries.iter().zip(rows.iter_mut()).enumerate()
                        {
                            let profile = &entry.profile;
                            if profile.folder.is_empty() {
                                ui.label(&profile.name);
                            } else {
                                ui.label(format!("{}/{}", profile.folder, profile.name));
                            }
                            ui.label(profile.environment.label());
                            ui.label(if entry.password.is_some() {
                                "with password"
                            } else {
                                ""
                            });
                            match status {
                                Status::New => {
                                    ui.label("new");
                                }
                                Status::Exists => {
                                    ui.label("same name exists");
                                    egui::ComboBox::from_id_salt(("import-choice", index))
                                        .selected_text(choice.label())
                                        .show_ui(ui, |ui| {
                                            for option in Choice::ALL {
                                                ui.selectable_value(choice, option, option.label());
                                            }
                                        });
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
        ui.horizontal(|ui| {
            if ui.button(IMPORT).clicked() {
                return Some(ImportAction::Import);
            }
            ui.button(CANCEL).clicked().then_some(ImportAction::Cancel)
        })
        .inner
    }
}

/// The spinner and line a dialog shows while the export password is worked on.
fn working(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(WORKING);
    });
}
