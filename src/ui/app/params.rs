//! Query parameters and Paste with binds: the windows that ask for the values of a script's
//! parameters and for a pasted bind log, and the run of the filled-in text.

use std::collections::HashMap;

use crate::engine::Kind;
use crate::sql::params::{bind, parameters, paste_binds};

use super::App;

/// Title of the window that asks for the values of the parameters.
pub(super) const PARAMETERS_TITLE: &str = "Query parameters";

/// Title of the window that takes a pasted bind log.
pub(super) const BINDS_TITLE: &str = "Paste with binds";

/// Button of the parameter window that runs the filled-in script.
pub(super) const RUN: &str = "Run";

/// Button of the bind window that puts the statement in the editor.
pub(super) const INSERT: &str = "Insert";

/// Button that closes either window without doing anything.
pub(super) const CANCEL: &str = "Cancel";

/// Scripts whose values are remembered; the oldest memory goes when the app holds more.
const REMEMBERED: usize = 100;

/// A script waiting for the values of its parameters.
pub(super) struct ParamPrompt {
    /// The script as typed, parameters in it.
    pub(super) sql: String,
    /// Key and value typed so far, per parameter in order of appearance.
    pub(super) fields: Vec<(String, String)>,
}

/// The bind log being pasted, and why the last try gave no statement.
#[derive(Default)]
pub(super) struct BindsPrompt {
    /// The text pasted into the window.
    pub(super) log: String,
    /// What was wrong with it on the last Insert.
    pub(super) error: Option<String>,
}

impl App {
    /// Runs `sql` as the editor asked: a SQL script with parameters first asks for their values, and
    /// what runs, through the gate, is the text with them filled in.
    pub(super) fn run_with_parameters(&mut self, sql: String) {
        let names = if self.tab_kind() == Kind::Mssql {
            parameters(&sql)
        } else {
            Vec::new()
        };
        if names.is_empty() {
            self.run(sql);
            return;
        }
        let remembered = self.param_memory.get(&sql);
        let fields = names
            .into_iter()
            .map(|name| {
                let value = remembered
                    .and_then(|values| values.get(&name))
                    .cloned()
                    .unwrap_or_default();
                (name, value)
            })
            .collect();
        self.param_prompt = Some(ParamPrompt { sql, fields });
    }

    /// Opens the window that takes a pasted bind log.
    pub(super) fn open_binds_prompt(&mut self) {
        self.binds_prompt = Some(BindsPrompt::default());
    }

    /// The window with one field per parameter, shown until the script runs or the user cancels.
    pub(super) fn show_param_prompt(&mut self, ctx: &egui::Context) {
        let Some(prompt) = &mut self.param_prompt else {
            return;
        };
        let (mut run, mut cancel) = (false, false);
        egui::Window::new(PARAMETERS_TITLE).show(ctx, |ui| {
            for (name, value) in &mut prompt.fields {
                ui.horizontal(|ui| {
                    ui.label(name.as_str());
                    ui.add(egui::TextEdit::singleline(value).hint_text("value, or NULL"));
                });
            }
            ui.horizontal(|ui| {
                run = ui.button(RUN).clicked();
                cancel = ui.button(CANCEL).clicked();
            });
        });
        if run {
            self.run_prompted();
        } else if cancel {
            self.param_prompt = None;
        }
    }

    /// Remembers the values of the open prompt for its script and runs the script with them.
    fn run_prompted(&mut self) {
        let Some(prompt) = self.param_prompt.take() else {
            return;
        };
        let values: HashMap<String, String> = prompt.fields.into_iter().collect();
        let filled = bind(&prompt.sql, &values);
        if self.param_memory.len() >= REMEMBERED {
            self.param_memory.clear();
        }
        self.param_memory.insert(prompt.sql, values);
        self.run(filled);
    }

    /// The window that turns a pasted Hibernate or p6spy log into SQL at the cursor.
    pub(super) fn show_binds_prompt(&mut self, ctx: &egui::Context) {
        let Some(prompt) = &mut self.binds_prompt else {
            return;
        };
        let (mut insert, mut cancel) = (false, false);
        egui::Window::new(BINDS_TITLE).show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut prompt.log)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace)
                            .hint_text("the SQL line and the binding parameter lines"),
                    );
                });
            if let Some(error) = &prompt.error {
                ui.colored_label(egui::Color32::LIGHT_RED, error);
            }
            ui.horizontal(|ui| {
                insert = ui.button(INSERT).clicked();
                cancel = ui.button(CANCEL).clicked();
            });
        });
        if insert {
            self.insert_binds();
        } else if cancel {
            self.binds_prompt = None;
        }
    }

    /// Puts the statement behind the pasted log in the editor and closes the window, or keeps the
    /// window open with the reason the log gave none.
    fn insert_binds(&mut self) {
        let Some(prompt) = &mut self.binds_prompt else {
            return;
        };
        match paste_binds(&prompt.log) {
            Ok(sql) => {
                self.binds_prompt = None;
                self.insert_at_cursor(&sql);
            }
            Err(error) => prompt.error = Some(error),
        }
    }
}
