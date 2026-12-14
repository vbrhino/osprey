//! The AI provider settings window: the configured commands, the form that edits one, save and delete.

use std::sync::Arc;

use crate::build_info;
use crate::engine::Kind;
use crate::store::ai::AiProvider;
use crate::store::history::DEFAULT_RETENTION_DAYS;
use crate::store::settings::{DEFAULT_ROW_LIMIT, DEFAULT_SLOW_ROWS, SecretStore, Snippet};
use crate::ui::icons;

/// Width of the text fields in the provider form.
const FIELD_WIDTH: f32 = 260.0;

/// The button that opens the password storage dialog.
pub(crate) const PASSWORD_STORAGE: &str = "Password storage";

/// The button that changes the master password of the vault.
pub(crate) const CHANGE_MASTER: &str = "Change master password";

/// The commands the form offers as examples under its command field.
const EXAMPLES: [&str; 3] = ["claude -p", "qwen", "ollama run qwen3"];

/// What the window warns the user about: the prompt carries the app's data to the command.
const NOTE: &str = "The prompt carries schema, SQL and, when you include them, result rows: \
                   run the command without tool or file permissions.";

/// What the settings window asks the app to do.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingsAction {
    /// Write this provider; the store clears the default on the others.
    Save(AiProvider),
    /// Remove the provider with this id.
    Delete(i64),
    /// Keep the history this many days; 0 keeps all of it.
    HistoryRetention(u32),
    /// Pause a run after this many rows; 0 never pauses.
    RowLimit(u64),
    /// Ask before a table-tab sort or filter over this many rows; 0 never asks.
    SlowRows(u64),
    /// Keep exactly these snippets as the user's own.
    Snippets(Vec<Snippet>),
    /// Open the password storage dialog to choose another store.
    PasswordStorage,
    /// Open the modal that changes the master password of the vault.
    ChangeMasterPassword,
}

/// The provider being edited: `command` is the one line the user types, program and args come from it.
struct Form {
    provider: AiProvider,
    command: String,
    confirm_delete: bool,
    error: Option<String>,
}

impl Form {
    /// A form on `provider`, its program and args shown as one command line.
    fn new(provider: AiProvider) -> Self {
        let command = command_line(&provider);
        Self {
            provider,
            command,
            confirm_delete: false,
            error: None,
        }
    }
}

/// The configured AI providers, and the form editing one of them.
pub struct Settings {
    /// Whether the connection bar polls and shows the server health.
    pub server_health: bool,
    /// Days a history entry is kept after it last ran; 0 keeps all.
    pub history_retention_days: u32,
    /// Rows a run reads before it pauses; 0 reads without a pause.
    pub row_limit: u64,
    /// Rows at which a table-tab sort or filter that cannot use an index asks first; 0 never asks.
    pub slow_rows: u64,
    /// Where passwords are kept, as the app last chose; None before the first choice.
    pub secret_store: Option<SecretStore>,
    providers: Vec<AiProvider>,
    form: Option<Form>,
    snippets: Arc<Vec<Snippet>>,
}

impl Settings {
    /// The window over the providers already in the store.
    pub fn new(providers: Vec<AiProvider>) -> Self {
        Self {
            server_health: true,
            history_retention_days: DEFAULT_RETENTION_DAYS,
            row_limit: DEFAULT_ROW_LIMIT,
            slow_rows: DEFAULT_SLOW_ROWS,
            secret_store: None,
            providers,
            form: None,
            snippets: Arc::default(),
        }
    }

    /// The snippets the user wrote, shared with the editors.
    pub fn snippets(&self) -> Arc<Vec<Snippet>> {
        Arc::clone(&self.snippets)
    }

    /// Replace the snippets the window lists, as the app does when it reads them from the store.
    pub fn set_snippets(&mut self, snippets: Vec<Snippet>) {
        self.snippets = Arc::new(snippets);
    }

    /// Replace the list, as the app does after a save or a delete wrote to the store.
    pub fn set_providers(&mut self, providers: Vec<AiProvider>) {
        self.providers = providers;
    }

    /// Draw the window while `open` says it is; `Some(action)` for what the user asked for.
    pub fn show(&mut self, ctx: &egui::Context, open: &mut bool) -> Option<SettingsAction> {
        if !*open {
            return None;
        }
        egui::Window::new("Settings")
            .collapsible(false)
            .resizable([true, false])
            .default_pos([320.0, 120.0])
            .open(open)
            .show(ctx, |ui| self.draw(ui))
            .and_then(|response| response.inner.flatten())
    }

    /// The snippets the user wrote, one row each, with the Add button under them; `Some(action)` for
    /// every change.
    fn show_snippets(&mut self, ui: &mut egui::Ui) -> Option<SettingsAction> {
        let mut changed = false;
        let mut removed = None;
        let snippets = Arc::make_mut(&mut self.snippets);
        egui::CollapsingHeader::new("Snippets")
            .id_salt("snippets")
            .show(ui, |ui| {
                ui.weak(
                    "Type the abbreviation and press Tab. $1 to $9 are tab stops, $0 the last.",
                );
                for (index, snippet) in snippets.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt(("snippet-engine", index))
                            .selected_text(snippet.engine.display())
                            .show_ui(ui, |ui| {
                                for kind in Kind::ALL {
                                    changed |= ui
                                        .selectable_value(&mut snippet.engine, kind, kind.display())
                                        .changed();
                                }
                            });
                        changed |= ui
                            .add(
                                egui::TextEdit::singleline(&mut snippet.abbreviation)
                                    .desired_width(80.0)
                                    .hint_text("abbreviation"),
                            )
                            .changed();
                        changed |= ui
                            .add(
                                egui::TextEdit::multiline(&mut snippet.template)
                                    .desired_width(FIELD_WIDTH)
                                    .desired_rows(2)
                                    .code_editor(),
                            )
                            .changed();
                        if ui.button("Delete").clicked() {
                            removed = Some(index);
                        }
                    });
                }
                if ui.button("Add snippet").clicked() {
                    snippets.push(Snippet {
                        engine: Kind::default(),
                        abbreviation: String::new(),
                        template: String::new(),
                    });
                }
            });
        if let Some(index) = removed {
            Arc::make_mut(&mut self.snippets).remove(index);
            changed = true;
        }
        changed.then(|| SettingsAction::Snippets(self.saved_snippets()))
    }

    /// The snippets worth keeping: a row without an abbreviation or a template is still being typed.
    fn saved_snippets(&self) -> Vec<Snippet> {
        self.snippets
            .iter()
            .filter(|snippet| !snippet.abbreviation.is_empty() && !snippet.template.is_empty())
            .cloned()
            .collect()
    }

    /// The providers on the left, the form of the open one on the right.
    fn draw(&mut self, ui: &mut egui::Ui) -> Option<SettingsAction> {
        let mut action = None;
        ui.checkbox(&mut self.server_health, "Server health");
        ui.horizontal(|ui| {
            ui.label("Keep history for");
            let days = egui::DragValue::new(&mut self.history_retention_days)
                .suffix(" days")
                .speed(1.0);
            let response = ui
                .add(days)
                .on_hover_text("0 keeps everything; starred entries are always kept");
            if response.drag_stopped() || response.lost_focus() {
                action = Some(SettingsAction::HistoryRetention(
                    self.history_retention_days,
                ));
            }
        });
        ui.horizontal(|ui| {
            ui.label("Row limit");
            let rows = egui::DragValue::new(&mut self.row_limit)
                .suffix(" rows")
                .speed(1000.0);
            let response = ui
                .add(rows)
                .on_hover_text("A run pauses after this many rows; 0 never pauses");
            if response.drag_stopped() || response.lost_focus() {
                action = Some(SettingsAction::RowLimit(self.row_limit));
            }
        });
        ui.horizontal(|ui| {
            ui.label("Ask before a slow sort or filter");
            let rows = egui::DragValue::new(&mut self.slow_rows)
                .suffix(" rows")
                .speed(1000.0);
            let response = ui.add(rows).on_hover_text(
                "A table-tab sort or filter that no index can serve asks above this many rows; \
                 0 never asks",
            );
            if response.drag_stopped() || response.lost_focus() {
                action = Some(SettingsAction::SlowRows(self.slow_rows));
            }
        });
        action = self.show_password_storage(ui).or(action);
        action = self.show_snippets(ui).or(action);
        ui.separator();
        ui.columns(2, |columns| {
            self.show_list(&mut columns[0]);
            action = self.show_form(&mut columns[1]).or(action.take());
        });
        // The build this window runs on, so a report can name it. The crate version alone cannot:
        // every build says the same thing.
        ui.separator();
        ui.weak(format!("Osprey {}", build_info::short()))
            .on_hover_text(build_info::summary());
        action
    }

    /// Where passwords are kept, with the buttons that change the store and the vault's master password.
    fn show_password_storage(&self, ui: &mut egui::Ui) -> Option<SettingsAction> {
        ui.horizontal(|ui| {
            let store = match self.secret_store {
                Some(SecretStore::Os) => "OS keychain",
                Some(SecretStore::Vault) => "Osprey vault",
                Some(SecretStore::Session) => "this session only",
                None => "not chosen",
            };
            ui.label(format!("Passwords: {store}"));
            if ui.button(PASSWORD_STORAGE).clicked() {
                return Some(SettingsAction::PasswordStorage);
            }
            (self.secret_store == Some(SecretStore::Vault) && ui.button(CHANGE_MASTER).clicked())
                .then_some(SettingsAction::ChangeMasterPassword)
        })
        .inner
    }

    /// The list of providers with the New and Delete buttons under it.
    fn show_list(&mut self, ui: &mut egui::Ui) {
        let editing = self.form.as_ref().and_then(|form| form.provider.id);
        let mut opened: Option<i64> = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for provider in &self.providers {
                    let row = ui
                        .horizontal(|ui| {
                            let name = ui.selectable_label(
                                provider.id.is_some() && provider.id == editing,
                                &provider.name,
                            );
                            ui.weak(command_line(provider));
                            if provider.local {
                                ui.weak("local");
                            }
                            if provider.is_default {
                                let star = egui::RichText::new(icons::STAR)
                                    .color(ui.visuals().selection.stroke.color);
                                ui.label(star);
                            }
                            name
                        })
                        .inner;
                    if row.clicked() {
                        opened = provider.id;
                    }
                }
            });

        if let Some(id) = opened {
            self.open_form(id);
        }

        ui.separator();
        let deletable = self
            .form
            .as_ref()
            .is_some_and(|form| form.provider.id.is_some());
        ui.horizontal(|ui| {
            if ui.button("New").clicked() {
                let first = self.providers.is_empty();
                self.form = Some(Form::new(untitled(first)));
            }
            if ui
                .add_enabled(deletable, egui::Button::new("Delete"))
                .clicked()
            {
                self.ask_delete();
            }
        });
    }

    /// The form of the provider being edited; `Some(action)` for a Save or a confirmed Delete.
    fn show_form(&mut self, ui: &mut egui::Ui) -> Option<SettingsAction> {
        let Some(form) = self.form.as_mut() else {
            ui.weak("Select a provider, or press New.");
            return None;
        };

        egui::Grid::new("ai-provider")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                ui.label("Name");
                ui.add(
                    egui::TextEdit::singleline(&mut form.provider.name).desired_width(FIELD_WIDTH),
                );
                ui.end_row();

                ui.label("Command");
                ui.add(
                    egui::TextEdit::singleline(&mut form.command)
                        .desired_width(FIELD_WIDTH)
                        .hint_text("the program, then its arguments"),
                );
                ui.end_row();

                ui.checkbox(&mut form.provider.local, "Local model");
                ui.end_row();

                ui.checkbox(&mut form.provider.share_server, "Tell it the server name");
                ui.end_row();

                ui.checkbox(&mut form.provider.share_error, "Send the last error text");
                ui.end_row();

                ui.checkbox(&mut form.provider.is_default, "Default");
                ui.end_row();
            });

        ui.horizontal_wrapped(|ui| {
            ui.weak("Examples:");
            for example in EXAMPLES {
                ui.monospace(example);
            }
        });
        ui.weak(NOTE);

        let mut saved = false;
        let mut confirmed = false;
        let mut close = false;

        if form.confirm_delete {
            ui.horizontal(|ui| {
                ui.label("Delete");
                ui.label(&form.provider.name);
                ui.label("?");
                if ui.button("Yes").clicked() {
                    confirmed = true;
                    close = true;
                }
                if ui.button("No").clicked() {
                    form.confirm_delete = false;
                }
            });
        }

        ui.horizontal(|ui| {
            if ui.button("Save").clicked() {
                match commit(form) {
                    Ok(provider) => {
                        form.provider = provider;
                        saved = true;
                        close = true;
                    }
                    Err(error) => form.error = Some(error),
                }
            }
            if ui.button("Cancel").clicked() {
                close = true;
            }
        });

        if let Some(error) = &form.error {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, error);
        }

        if !close {
            return None;
        }
        let form = self.form.take()?;
        if confirmed {
            return form.provider.id.map(SettingsAction::Delete);
        }
        saved.then_some(SettingsAction::Save(form.provider))
    }

    /// Open the form on the provider with this id.
    fn open_form(&mut self, id: i64) {
        let found = self
            .providers
            .iter()
            .find(|provider| provider.id == Some(id))
            .cloned();
        if let Some(provider) = found {
            self.form = Some(Form::new(provider));
        }
    }

    /// Ask before deleting the provider the open form shows.
    fn ask_delete(&mut self) {
        if let Some(form) = self.form.as_mut() {
            form.confirm_delete = true;
        }
    }
}

/// `program` + args split shell-like (quotes respected), for the single "command" text field.
pub fn split_command(line: &str) -> Result<(String, Vec<String>), String> {
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut chars = line.chars();

    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(escaped) => {
                    word.push(escaped);
                    started = true;
                }
                None => return Err("A command may not end in a backslash.".into()),
            },
            '\'' | '"' => {
                started = true;
                loop {
                    match chars.next() {
                        None => return Err(format!("Close the {c} in the command.")),
                        Some(inner) if inner == c => break,
                        Some('\\') if c == '"' => match chars.next() {
                            None => return Err("Close the \" in the command.".into()),
                            Some(escaped @ ('"' | '\\')) => word.push(escaped),
                            Some(escaped) => {
                                word.push('\\');
                                word.push(escaped);
                            }
                        },
                        Some(inner) => word.push(inner),
                    }
                }
            }
            other if other.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            other => {
                word.push(other);
                started = true;
            }
        }
    }
    if started {
        words.push(word);
    }

    let mut words = words.into_iter();
    match words.next() {
        None => Err("Enter a command, for example: claude -p".into()),
        Some(program) => Ok((program, words.collect())),
    }
}

/// The provider a `New` form starts from: nothing filled in, the first provider becoming the default.
fn untitled(first: bool) -> AiProvider {
    AiProvider {
        id: None,
        name: String::new(),
        program: String::new(),
        args: Vec::new(),
        local: false,
        share_server: false,
        share_error: false,
        is_default: first,
    }
}

/// The one command line a provider's program and args show as.
fn command_line(provider: &AiProvider) -> String {
    let mut line = quoted(&provider.program);
    for arg in &provider.args {
        line.push(' ');
        line.push_str(&quoted(arg));
    }
    line
}

/// A word as `split_command` reads it back: quoted when a bare word would not survive the split.
fn quoted(word: &str) -> String {
    let needs_quotes = word
        .chars()
        .any(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '\\'));
    if !needs_quotes {
        return word.to_owned();
    }
    let mut quoted = String::from("\"");
    for c in word.chars() {
        if matches!(c, '"' | '\\') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    quoted
}

/// The provider this form asks for, `Err` for the first thing that stops it from being saved.
fn commit(form: &Form) -> Result<AiProvider, String> {
    let name = form.provider.name.trim();
    if name.is_empty() {
        return Err("Enter a name for this provider.".into());
    }
    let (program, args) = split_command(&form.command)?;
    Ok(AiProvider {
        id: form.provider.id,
        name: name.to_owned(),
        program,
        args,
        local: form.provider.local,
        share_server: form.provider.share_server,
        share_error: form.provider.share_error,
        is_default: form.provider.is_default,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A provider as it comes back from the store, with its id.
    fn stored(
        id: i64,
        name: &str,
        program: &str,
        args: &[&str],
        local: bool,
        is_default: bool,
    ) -> AiProvider {
        AiProvider {
            id: Some(id),
            name: name.into(),
            program: program.into(),
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
            local,
            share_server: false,
            share_error: false,
            is_default,
        }
    }

    /// One frame of the window: the action it asks for and the shapes it drew. A window lays out its
    /// contents on the frame after the one that placed it, so that frame runs first.
    fn frame(
        settings: &mut Settings,
        ctx: &egui::Context,
        open: &mut bool,
        events: impl IntoIterator<Item = egui::Event>,
    ) -> (Option<SettingsAction>, Vec<egui::epaint::ClippedShape>) {
        step(settings, ctx, open, []);
        step(settings, ctx, open, events)
    }

    /// One egui frame of the window.
    fn step(
        settings: &mut Settings,
        ctx: &egui::Context,
        open: &mut bool,
        events: impl IntoIterator<Item = egui::Event>,
    ) -> (Option<SettingsAction>, Vec<egui::epaint::ClippedShape>) {
        let input = egui::RawInput {
            events: events.into_iter().collect(),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 800.0),
            )),
            ..Default::default()
        };
        let mut action = None;
        let mut output = ctx.run_ui(input, |_ui| action = settings.show(ctx, open));
        output.textures_delta.clear();
        (action, output.shapes)
    }

    /// The text the window draws in its current state.
    fn texts(settings: &mut Settings, ctx: &egui::Context, open: &mut bool) -> Vec<String> {
        frame(settings, ctx, open, [])
            .1
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    /// Press and release at `pos`: one click on whatever is drawn there.
    fn click(pos: egui::Pos2) -> [egui::Event; 3] {
        [
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    /// The middle of the button, or row, whose text is `label`.
    fn center(shapes: &[egui::epaint::ClippedShape], label: &str) -> egui::Pos2 {
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    Some(text.pos + text.galley.rect.center().to_vec2())
                }
                _ => None,
            })
            .expect("label is drawn")
    }

    /// Press the button, or select the row, whose text is `label`.
    fn press(
        settings: &mut Settings,
        ctx: &egui::Context,
        open: &mut bool,
        label: &str,
    ) -> Option<SettingsAction> {
        let (_, shapes) = frame(settings, ctx, open, []);
        frame(settings, ctx, open, click(center(&shapes, label))).0
    }

    /// The open form, panicking when none is open.
    fn the_form(settings: &Settings) -> &Form {
        settings.form.as_ref().expect("a form is open")
    }

    // an unquoted space is the only thing that splits an argument: dropping the quotes, or splitting
    // inside them, hands the runner "qwen3" and "7b" instead of one "qwen3 7b".
    #[test]
    fn a_quoted_space_stays_one_argument() {
        assert_eq!(
            split_command("ollama run \"qwen3 7b\""),
            Ok(("ollama".into(), vec!["run".into(), "qwen3 7b".into()]))
        );
        assert_eq!(
            split_command("claude\t-p 'answer in SQL'"),
            Ok(("claude".into(), vec!["-p".into(), "answer in SQL".into()]))
        );
    }

    // a backslash that is dropped, or that only escapes quotes, turns `qwen3\ 7b` into two arguments.
    #[test]
    fn a_backslash_keeps_the_next_character_in_the_word() {
        assert_eq!(
            split_command("ollama run qwen3\\ 7b"),
            Ok(("ollama".into(), vec!["run".into(), "qwen3 7b".into()]))
        );
        assert_eq!(
            split_command("claude \"say \\\"hi\\\"\""),
            Ok(("claude".into(), vec!["say \"hi\"".into()]))
        );
    }

    // escaping inside the quotes mangles a path: `C:\models\qwen3` comes out with its backslashes
    // gone and the model is never found.
    #[test]
    fn inside_quotes_a_backslash_stays_a_backslash() {
        assert_eq!(
            split_command("ollama run 'C:\\models\\qwen3'"),
            Ok((
                "ollama".into(),
                vec!["run".into(), "C:\\models\\qwen3".into()]
            ))
        );
        assert_eq!(
            split_command("ollama run \"C:\\models\\qwen3\""),
            Ok((
                "ollama".into(),
                vec!["run".into(), "C:\\models\\qwen3".into()]
            ))
        );
        assert_eq!(
            split_command("claude 'C:\\models\\'"),
            Ok(("claude".into(), vec!["C:\\models\\".into()]))
        );
    }

    // an unclosed quote or escape silently swallows the rest of the line: the runner starts a command
    // with half an argument and the user reads that as the model refusing.
    #[test]
    fn an_unclosed_quote_or_escape_is_an_error() {
        assert_eq!(
            split_command("claude -p 'answer in SQL"),
            Err("Close the ' in the command.".into())
        );
        assert!(split_command("claude \"say \\\"hi\\\"").is_err());
        assert_eq!(
            split_command("claude -p \\"),
            Err("A command may not end in a backslash.".into())
        );
    }

    // an empty command saved as program "" makes the AI panel fail on every request, and a line of
    // only spaces is the same empty command.
    #[test]
    fn an_empty_command_is_an_error() {
        assert_eq!(
            split_command(""),
            Err("Enter a command, for example: claude -p".into())
        );
        assert_eq!(
            split_command("   "),
            Err("Enter a command, for example: claude -p".into())
        );
    }

    // a quoted empty argument is one argument the command expects, and a quote glued to a word is one
    // word: treating a quote as a separator, or an empty word as no word, loses both.
    #[test]
    fn an_empty_quoted_argument_and_a_quote_glued_to_a_word_stay_arguments() {
        assert_eq!(
            split_command("claude -p \"\""),
            Ok(("claude".into(), vec!["-p".into(), "".into()]))
        );
        assert_eq!(
            split_command("claude 'a'\"b c\"d"),
            Ok(("claude".into(), vec!["ab cd".into()]))
        );
    }

    // the list is how a user sees which command a name runs and which one the panel starts: a dropped
    // `local` or star hides that a cloud model gets the prompt.
    #[test]
    fn the_list_shows_name_command_local_flag_and_default_star() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(vec![
            stored(1, "Anthropic", "claude", &["-p"], false, true),
            stored(2, "Ollama", "ollama", &["run", "qwen3"], true, false),
        ]);

        let drawn = texts(&mut settings, &ctx, &mut open);
        for label in [
            "Anthropic",
            "claude -p",
            "Ollama",
            "ollama run qwen3",
            "local",
            icons::STAR,
        ] {
            assert!(drawn.iter().any(|text| text == label), "{label}");
        }
        assert_eq!(
            drawn.iter().filter(|text| **text == icons::STAR).count(),
            1,
            "only one provider is the default"
        );
    }

    // without the examples nobody knows what to type, and without the note the user runs a tool-carrying
    // CLI on a prompt full of schema, SQL and result rows.
    #[test]
    fn the_form_shows_the_examples_and_the_warning() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(Vec::new());

        press(&mut settings, &ctx, &mut open, "New");
        let drawn = texts(&mut settings, &ctx, &mut open);
        for label in ["claude -p", "qwen", "ollama run qwen3"] {
            assert!(drawn.iter().any(|text| text == label), "{label}");
        }
        let note = drawn
            .iter()
            .find(|text| text.contains("prompt"))
            .expect("the note is drawn");
        for fact in [
            "schema",
            "SQL",
            "result rows",
            "without tool or file permissions",
        ] {
            assert!(note.contains(fact), "{note}");
        }
    }

    // the runner starts `program` with `args`: a Save that hands over the whole line, or forgets the
    // split, starts a command called "claude -p".
    #[test]
    fn save_splits_the_command_line_into_program_and_args() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings =
            Settings::new(vec![stored(1, "Anthropic", "claude", &["-p"], false, true)]);

        press(&mut settings, &ctx, &mut open, "New");
        let form = settings.form.as_mut().expect("New opens a form");
        form.provider.name = " Ollama ".into();
        form.provider.local = true;
        form.command = "ollama run qwen3".into();

        assert_eq!(
            press(&mut settings, &ctx, &mut open, "Save"),
            Some(SettingsAction::Save(AiProvider {
                id: None,
                name: "Ollama".into(),
                program: "ollama".into(),
                args: vec!["run".into(), "qwen3".into()],
                local: true,
                share_server: false,
                share_error: false,
                is_default: false,
            }))
        );
        assert!(settings.form.is_none(), "the form closes with its save");
    }

    // with no default at all the AI panel has nothing preselected, and a second provider that starts
    // as the default silently moves the panel onto another command.
    #[test]
    fn only_the_first_new_provider_starts_as_the_default() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(Vec::new());

        press(&mut settings, &ctx, &mut open, "New");
        assert!(the_form(&settings).provider.is_default);

        settings.set_providers(vec![stored(
            1,
            "Ollama",
            "ollama",
            &["run", "qwen3"],
            true,
            true,
        )]);
        press(&mut settings, &ctx, &mut open, "New");
        assert!(!the_form(&settings).provider.is_default);
    }

    // is_empty without trim saves a provider named only spaces: the list shows a blank row nobody can
    // tell apart, and the store orders providers by name.
    #[test]
    fn a_blank_name_is_not_saved() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(Vec::new());

        press(&mut settings, &ctx, &mut open, "New");
        let form = settings.form.as_mut().expect("New opens a form");
        form.provider.name = "  ".into();
        form.command = "qwen".into();

        assert_eq!(press(&mut settings, &ctx, &mut open, "Save"), None);
        assert_eq!(
            the_form(&settings).error.as_deref(),
            Some("Enter a name for this provider.")
        );
    }

    // a form that ignores what split_command answers saves a command the runner can never start.
    #[test]
    fn a_command_that_does_not_split_is_not_saved() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(Vec::new());

        press(&mut settings, &ctx, &mut open, "New");
        let form = settings.form.as_mut().expect("New opens a form");
        form.provider.name = "ollama".into();
        form.command = "ollama run \"qwen3".into();

        assert_eq!(press(&mut settings, &ctx, &mut open, "Save"), None);
        assert_eq!(
            the_form(&settings).error.as_deref(),
            Some("Close the \" in the command.")
        );
    }

    // an argument holding a space, a quote or a backslash has to come back quoted and escaped: left
    // bare, the next save of that form splits it or drops the character.
    #[test]
    fn an_argument_with_spaces_or_quotes_survives_the_form_round_trip() {
        let ctx = egui::Context::default();
        let mut open = true;
        let saved = stored(
            7,
            "Ollama",
            "ollama",
            &["run", "qwen3 7b", "say \"hi\"", "C:\\x", "it's"],
            true,
            false,
        );
        let mut settings = Settings::new(vec![saved.clone()]);

        press(&mut settings, &ctx, &mut open, "Ollama");
        assert_eq!(
            the_form(&settings).command,
            "ollama run \"qwen3 7b\" \"say \\\"hi\\\"\" \"C:\\\\x\" \"it's\""
        );
        assert_eq!(
            press(&mut settings, &ctx, &mut open, "Save"),
            Some(SettingsAction::Save(saved))
        );
    }

    // a Delete that acts on its own button press removes a provider, and the requests configured with
    // it, before the user meant it.
    #[test]
    fn delete_asks_before_it_removes_the_provider() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(vec![stored(
            7,
            "Ollama",
            "ollama",
            &["run", "qwen3"],
            true,
            false,
        )]);

        press(&mut settings, &ctx, &mut open, "Ollama");
        assert_eq!(
            press(&mut settings, &ctx, &mut open, "Delete"),
            None,
            "the button only asks"
        );
        assert!(the_form(&settings).confirm_delete);
        assert_eq!(
            press(&mut settings, &ctx, &mut open, "Yes"),
            Some(SettingsAction::Delete(7))
        );
        assert!(settings.form.is_none(), "the form closes with its delete");
    }

    // a No that deletes anyway, or that leaves the form asking, removes the provider on the next Yes.
    #[test]
    fn no_in_the_confirmation_removes_nothing() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(vec![stored(
            7,
            "Ollama",
            "ollama",
            &["run", "qwen3"],
            true,
            false,
        )]);

        press(&mut settings, &ctx, &mut open, "Ollama");
        press(&mut settings, &ctx, &mut open, "Delete");
        assert_eq!(press(&mut settings, &ctx, &mut open, "No"), None);
        assert!(!the_form(&settings).confirm_delete);
    }

    // Cancel throws the form away: a Cancel that saves, or that leaves the form open, writes half an
    // edit over the provider and keeps its fields on screen.
    #[test]
    fn cancel_closes_the_form_without_saving_anything() {
        let ctx = egui::Context::default();
        let mut open = true;
        let saved = stored(7, "Ollama", "ollama", &["run", "qwen3"], true, false);
        let mut settings = Settings::new(vec![saved.clone()]);

        press(&mut settings, &ctx, &mut open, "Ollama");
        settings
            .form
            .as_mut()
            .expect("the row opens the form")
            .provider
            .name = "renamed".into();

        assert_eq!(press(&mut settings, &ctx, &mut open, "Cancel"), None);
        assert!(settings.form.is_none(), "Cancel closes the form");
        assert_eq!(settings.providers, vec![saved], "nothing was written");
    }

    // Delete on a provider the store has never seen has no id to hand over: it would ask the app to
    // remove something it cannot find.
    #[test]
    fn delete_stays_off_for_a_provider_that_was_never_saved() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(Vec::new());

        press(&mut settings, &ctx, &mut open, "New");
        assert_eq!(press(&mut settings, &ctx, &mut open, "Delete"), None);
        let form = the_form(&settings);
        assert!(
            form.provider.id.is_none() && !form.confirm_delete,
            "the New form stays open and asks for nothing"
        );
    }

    // a checkbox bound to a copy the save never reads, or one left out of the form, keeps sending a
    // sensitive prompt to a cloud model whatever the user ticked.
    #[test]
    fn the_checkboxes_travel_into_the_saved_provider() {
        let ctx = egui::Context::default();
        let mut open = true;
        let saved = stored(7, "Ollama", "ollama", &["run", "qwen3"], false, false);
        let mut settings = Settings::new(vec![saved.clone()]);

        press(&mut settings, &ctx, &mut open, "Ollama");
        press(&mut settings, &ctx, &mut open, "Local model");
        press(&mut settings, &ctx, &mut open, "Tell it the server name");
        press(&mut settings, &ctx, &mut open, "Send the last error text");
        press(&mut settings, &ctx, &mut open, "Default");

        assert_eq!(
            press(&mut settings, &ctx, &mut open, "Save"),
            Some(SettingsAction::Save(AiProvider {
                local: true,
                share_server: true,
                share_error: true,
                is_default: true,
                ..saved
            }))
        );
    }

    // the app closes the window by setting `open` to false: drawing it anyway keeps its buttons alive
    // behind the rest of the interface.
    #[test]
    fn a_closed_window_draws_nothing_and_asks_for_nothing() {
        let ctx = egui::Context::default();
        let mut open = false;
        let mut settings = Settings::new(vec![stored(
            1,
            "Ollama",
            "ollama",
            &["run", "qwen3"],
            true,
            true,
        )]);

        assert_eq!(frame(&mut settings, &ctx, &mut open, []).0, None);
        assert!(
            !texts(&mut settings, &ctx, &mut open)
                .iter()
                .any(|text| text == "New")
        );
    }

    // Rows still being typed must not reach the store, or a save mid-edit keeps an empty snippet that
    // later expands to nothing; the window also has to hand back what it was given.
    #[test]
    fn editing_the_snippets_emits_only_complete_rows() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(Vec::new());
        let snippet = |abbreviation: &str, template: &str| Snippet {
            engine: Kind::Mssql,
            abbreviation: abbreviation.to_owned(),
            template: template.to_owned(),
        };
        settings.set_snippets(vec![
            snippet("one", "SELECT 1"),
            snippet("two", "SELECT 2"),
            snippet("", "SELECT 3"),
            snippet("four", ""),
        ]);
        assert_eq!(settings.snippets().len(), 4);

        press(&mut settings, &ctx, &mut open, "Snippets");
        assert_eq!(
            press(&mut settings, &ctx, &mut open, "Delete"),
            Some(SettingsAction::Snippets(vec![snippet("two", "SELECT 2")]))
        );
    }

    // The window has to name the build it runs on: the crate version is the same for every build,
    // so a report that quotes only that says nothing about which one the user is looking at.
    #[test]
    fn the_window_names_the_build_it_runs_on() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut settings = Settings::new(Vec::new());
        let drawn = texts(&mut settings, &ctx, &mut open);
        assert!(
            drawn.iter().any(|text| text.contains(build_info::BUILD_ID)),
            "{drawn:?}"
        );
    }
}
