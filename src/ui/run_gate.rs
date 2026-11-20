//! The decision in front of every run, and the dialog it can open.

use crate::engine::Kind;
use crate::sql::batch::split_batches;

/// Reason of an override on a script the gate lets through anyway.
const NO_WRITE: &str = "no write detected";

/// Height of the script area, so a long script scrolls instead of growing the dialog off screen.
const SCRIPT_HEIGHT: f32 = 260.0;

/// Question of the single-use override on a read-only connection.
const OVERRIDE_TITLE: &str = "Run with writes allowed?";

/// Question of a run confirmed because the database asks for it.
const WRITE_TITLE: &str = "This script writes";

/// Question of a run that may read a whole big table.
const SLOW_TITLE: &str = "This may run long";

/// Button that lets the run go ahead.
const CONFIRM: &str = "Confirm";

/// Button that lets a run the guard warned about go ahead.
pub(crate) const RUN_ANYWAY: &str = "Run anyway";

/// Checkbox that stops the guard asking about this table again this session.
pub(crate) const DONT_ASK: &str = "Don't ask again for this table";

/// Button that stops the run.
const CANCEL: &str = "Cancel";

/// Names the modal so its state survives across frames.
const MODAL: &str = "run_gate_confirm";

/// Width of the dialog, so a wide script wraps inside it instead of off screen.
const WIDTH: f32 = 460.0;

/// What a run request does: send the script, or ask the user first.
#[derive(Clone, Debug, PartialEq)]
pub enum Gate {
    /// Send the script to the worker.
    Run {
        /// Skip the read-only gate and its backstop for this one command.
        allow_write: bool,
    },
    /// Ask the user first; the dialog shows `reason`.
    Confirm {
        /// Which question the dialog asks.
        kind: ConfirmKind,
        /// Why the run needs asking, in the gate's own words.
        reason: String,
    },
}

/// Which of the confirmations a run needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmKind {
    /// Writes on a read-only connection, allowed for this run only.
    Override,
    /// A write on a database that asks to be confirmed.
    Write,
    /// A table-tab run that may read the whole table.
    Slow,
}

/// What a run request does on an engine of `kind`: `read_only` and `override_on` of the connection,
/// `confirm_writes` of the database.
pub fn decide(
    kind: Kind,
    script: &str,
    read_only: bool,
    override_on: bool,
    confirm_writes: bool,
) -> Gate {
    if read_only {
        if override_on {
            return Gate::Confirm {
                kind: ConfirmKind::Override,
                reason: reason(kind, script),
            };
        }
        return Gate::Run { allow_write: false };
    }
    if confirm_writes && let Err(refused) = kind.check_read_only(script) {
        return Gate::Confirm {
            kind: ConfirmKind::Write,
            reason: refused.0,
        };
    }
    Gate::Run { allow_write: false }
}

/// What `kind`'s classifier has against `script`, or that it has nothing.
fn reason(kind: Kind, script: &str) -> String {
    match kind.check_read_only(script) {
        Ok(()) => NO_WRITE.to_owned(),
        Err(refused) => refused.0,
    }
}

/// The question a `ConfirmKind` asks, as the title of its dialog.
fn title(kind: ConfirmKind) -> &'static str {
    match kind {
        ConfirmKind::Override => OVERRIDE_TITLE,
        ConfirmKind::Write => WRITE_TITLE,
        ConfirmKind::Slow => SLOW_TITLE,
    }
}

/// The button that lets a `kind`'s run go ahead, in the words a user expects for that question.
fn confirm_label(kind: ConfirmKind) -> &'static str {
    match kind {
        ConfirmKind::Override | ConfirmKind::Write => CONFIRM,
        ConfirmKind::Slow => RUN_ANYWAY,
    }
}

/// How much the script holds: its lines and the `GO` batches that run (`GO 3` counts three).
/// Statements are not counted: T-SQL needs no `;` between them, so only a parser could find them.
fn counts(sql: &str) -> String {
    format!(
        "lines: {}, batches: {}",
        sql.lines().count(),
        split_batches(sql).len()
    )
}

/// The dialog a `Gate::Confirm` opens: which database, what it does, and what runs.
pub struct ConfirmDialog {
    sql: String,
    database: String,
    kind: ConfirmKind,
    reason: String,
    counts: String,
    /// Whether the user ticked `Don't ask again for this table`; only a slow run offers it.
    dont_ask: bool,
}

impl ConfirmDialog {
    /// The dialog for one run that needs asking.
    pub fn new(sql: String, database: String, kind: ConfirmKind, reason: String) -> Self {
        Self {
            counts: counts(&sql),
            sql,
            database,
            kind,
            reason,
            dont_ask: false,
        }
    }

    /// Draws the modal: `Some(true)` runs, `Some(false)` cancels, `None` asks again next frame.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<bool> {
        let modal = egui::Modal::new(egui::Id::unique(MODAL)).show(ctx, |ui| self.draw(ui));
        match modal.inner {
            Some(answer) => Some(answer),
            None if modal.should_close() => Some(false),
            None => None,
        }
    }

    /// The script the user is being asked about.
    pub fn sql(&self) -> &str {
        &self.sql
    }

    /// Which question the dialog asks.
    pub fn kind(&self) -> ConfirmKind {
        self.kind
    }

    /// Whether the user asked not to be asked about this table again; only a slow run offers it.
    pub fn dont_ask(&self) -> bool {
        self.dont_ask
    }

    /// The content of the modal: the question, its grounds, the script, and the two answers.
    fn draw(&mut self, ui: &mut egui::Ui) -> Option<bool> {
        ui.set_width(WIDTH);
        ui.heading(title(self.kind));
        ui.label(format!("Database: {}", self.database));
        ui.label(&self.reason);
        ui.separator();
        ui.label(&self.counts);
        egui::ScrollArea::both()
            .max_height(SCRIPT_HEIGHT)
            .show(ui, |ui| {
                ui.label(egui::RichText::new(&self.sql).monospace().small());
            });
        ui.add_space(8.0);
        if self.kind == ConfirmKind::Slow {
            ui.checkbox(&mut self.dont_ask, DONT_ASK);
        }
        let mut answer = None;
        ui.horizontal(|ui| {
            if ui.button(confirm_label(self.kind)).clicked() {
                answer = Some(true);
            }
            if ui.button(CANCEL).clicked() {
                answer = Some(false);
            }
        });
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A read-only connection needs no asking: the worker refuses the write itself. Run it with
    // allow_write off, or the override of an earlier run still applies.
    #[test]
    fn read_only_without_override_runs_without_write() {
        assert_eq!(
            decide(Kind::Mssql, "INSERT INTO t VALUES (1)", true, false, false),
            Gate::Run { allow_write: false }
        );
    }

    // confirm_writes is a setting of a database that allows writes; on a read-only connection it
    // must not open a dialog the user never asked for.
    #[test]
    fn read_only_ignores_the_confirm_writes_setting() {
        assert_eq!(
            decide(Kind::Mssql, "INSERT INTO t VALUES (1)", true, false, true),
            Gate::Run { allow_write: false }
        );
    }

    // The override is the one place a run may write, so it is the one that asks; the reason is the
    // gate's own words, which is what tells the user which statement they are approving.
    #[test]
    fn override_asks_with_the_gates_reason() {
        assert_eq!(
            decide(Kind::Mssql, "INSERT INTO t VALUES (1)", true, true, false),
            Gate::Confirm {
                kind: ConfirmKind::Override,
                reason: "INSERT is not allowed".to_owned()
            }
        );
    }

    // An override on a script that only reads still asks, because the run skips the backstop
    // transaction too; saying "no write detected" is what keeps that honest instead of silent.
    #[test]
    fn override_on_a_read_only_script_says_no_write_was_found() {
        assert_eq!(
            decide(Kind::Mssql, "SELECT 1", true, true, false),
            Gate::Confirm {
                kind: ConfirmKind::Override,
                reason: NO_WRITE.to_owned()
            }
        );
    }

    // Confirm-before-write is decided by the gate itself: a script it refuses writes, and the
    // reason has to name the statement, not the read-only prefix of another connection.
    #[test]
    fn confirm_writes_asks_for_a_script_the_gate_refuses() {
        assert_eq!(
            decide(Kind::Mssql, "DELETE FROM t", false, false, true),
            Gate::Confirm {
                kind: ConfirmKind::Write,
                reason: "DELETE is not allowed".to_owned()
            }
        );
    }

    // A script the gate accepts needs no confirmation on a writable database; asking for every run
    // there would train the user to press Confirm without reading.
    #[test]
    fn confirm_writes_leaves_a_read_only_script_alone() {
        assert_eq!(
            decide(Kind::Mssql, "SELECT 1", false, false, true),
            Gate::Run { allow_write: false }
        );
    }

    // The setting is per database and unset means off: without that, every run on a production
    // database would open a dialog.
    #[test]
    fn no_confirmation_without_the_setting() {
        assert_eq!(
            decide(Kind::Mssql, "UPDATE t SET a = 1", false, false, false),
            Gate::Run { allow_write: false }
        );
    }

    // Redis has no backstop transaction: on a read-only connection the worker refuses the write
    // itself, so the run goes out without asking and without an override.
    #[test]
    fn kv_read_only_runs_without_asking() {
        assert_eq!(
            decide(Kind::Redis, "SET a 1", true, false, false),
            Gate::Run { allow_write: false }
        );
    }

    // The override question has to name the Redis command the user is approving, in the Redis
    // gate's own words, not the SQL gate's words for another script.
    #[test]
    fn kv_override_asks_with_the_redis_reason() {
        assert_eq!(
            decide(Kind::Redis, "GET a\nSET a 1", true, true, false),
            Gate::Confirm {
                kind: ConfirmKind::Override,
                reason: "SET can change data or block the server".to_owned()
            }
        );
    }

    // Confirm-before-write on a Redis connection is decided line by line: a script of reads needs
    // no asking, a script with one write does.
    #[test]
    fn kv_confirm_writes_asks_only_for_a_script_that_writes() {
        assert_eq!(
            decide(Kind::Redis, "GET a", false, false, true),
            Gate::Run { allow_write: false }
        );
        assert_eq!(
            decide(Kind::Redis, "DEL a", false, false, true),
            Gate::Confirm {
                kind: ConfirmKind::Write,
                reason: "DEL can change data or block the server".to_owned()
            }
        );
    }

    // A line the Redis command parser cannot read is a line whose effect nobody knows, so it
    // counts as a write; treating it as a read would let `SET a` hide behind an unbalanced quote.
    #[test]
    fn kv_an_unparsable_line_counts_as_a_write() {
        assert_eq!(
            decide(Kind::Redis, "GET \"unclosed", false, false, true),
            Gate::Confirm {
                kind: ConfirmKind::Write,
                reason: crate::kv::command::parse_line("GET \"unclosed").unwrap_err()
            }
        );
    }

    // A dialog that answers on the frame it opens never shows its question; a modal keeps asking
    // until the user says something.
    #[test]
    fn dialog_stays_open_until_answered() {
        let ctx = egui::Context::default();
        let mut dialog = dialog();
        let (answer, _) = frame(&ctx, &mut dialog, &[]);
        assert_eq!(answer, None);
    }

    // Esc is how a user backs out of a dialog without reaching for the mouse; if the modal does not
    // consume it, the dialog hangs open over the editor.
    #[test]
    fn esc_cancels_the_dialog() {
        let ctx = egui::Context::default();
        let mut dialog = dialog();
        frame(&ctx, &mut dialog, &[]);
        let esc = [egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }];
        let (answer, _) = frame(&ctx, &mut dialog, &esc);
        assert_eq!(answer, Some(false));
    }

    // Confirm is the answer that lets a write through; if it is wired to the wrong button, the
    // user's yes is read as a no.
    #[test]
    fn confirm_button_answers_yes() {
        let ctx = egui::Context::default();
        let mut dialog = dialog();
        assert_eq!(click(&ctx, &mut dialog, CONFIRM), Some(true));
    }

    // Cancel is the only answer that stops a write; if it is wired to `Some(true)`, or dropped, the
    // user's no runs the script anyway.
    #[test]
    fn cancel_button_answers_no() {
        let ctx = egui::Context::default();
        let mut dialog = dialog();
        assert_eq!(click(&ctx, &mut dialog, CANCEL), Some(false));
    }

    // The two questions are not the same: one lets a write through a read-only connection for this
    // run only, the other confirms a write the database allows. A shared or swapped heading tells the
    // user the wrong thing about what Confirm would do.
    #[test]
    fn dialog_names_its_question_for_its_kind() {
        for (kind, heading) in [
            (ConfirmKind::Override, OVERRIDE_TITLE),
            (ConfirmKind::Write, WRITE_TITLE),
        ] {
            let ctx = egui::Context::default();
            let mut dialog = dialog_of(kind);
            let text = drawn_text(&shown(&ctx, &mut dialog));
            assert!(
                text.iter().any(|drawn| drawn == heading),
                "{kind:?} {text:?}"
            );
            assert!(
                text.iter().any(|drawn| drawn == "Database: Sales"),
                "{kind:?} {text:?}"
            );
            assert!(
                text.iter().any(|drawn| drawn == "UPDATE is not allowed"),
                "{kind:?} {text:?}"
            );
        }
    }

    // The user must see every statement they approve, not the first screen of it: a write on line
    // 40 hides behind a cut-off, and the counts tell how big the script is.
    #[test]
    fn dialog_shows_the_whole_script_and_its_counts() {
        let ctx = egui::Context::default();
        let mut text = script(2);
        text.push_str("\nUPDATE a SET x = 1\n");
        text.push_str(&script(36));
        text.push_str("\nGO\nDELETE FROM b");
        let mut dialog = ConfirmDialog::new(
            text,
            "Sales".to_owned(),
            ConfirmKind::Write,
            "UPDATE is not allowed".to_owned(),
        );
        let drawn = drawn_text(&shown(&ctx, &mut dialog));
        let body = drawn
            .iter()
            .find(|text| text.contains("UPDATE a SET x = 1"))
            .expect("the drawn script");
        assert!(body.contains("DELETE FROM b"), "{body}");
        assert!(
            drawn.iter().any(|text| text == "lines: 41, batches: 2"),
            "{drawn:?}"
        );
    }

    // The counts say what runs: a `GO 3` batch runs three times; counting the text once understates
    // the script.
    #[test]
    fn counts_are_of_what_runs() {
        let ctx = egui::Context::default();
        let mut dialog = ConfirmDialog::new(
            "SELECT 1; SELECT 2;\nGO 3".to_owned(),
            "Sales".to_owned(),
            ConfirmKind::Override,
            NO_WRITE.to_owned(),
        );
        let drawn = drawn_text(&shown(&ctx, &mut dialog));
        assert!(
            drawn.iter().any(|text| text == "lines: 2, batches: 3"),
            "{drawn:?}"
        );
    }

    /// One frame of the dialog: its answer, and the output a backend would consume.
    fn frame(
        ctx: &egui::Context,
        dialog: &mut ConfirmDialog,
        events: &[egui::Event],
    ) -> (Option<bool>, egui::FullOutput) {
        let mut answer = None;
        let mut output = ctx.run_pass(raw_input(events), |ctx| answer = dialog.show(ctx));
        output.textures_delta.clear();
        (answer, output)
    }

    /// Frames the dialog until it is on screen: egui paints a freshly opened area one frame late,
    /// so the frame that opens it carries no shapes.
    fn shown(ctx: &egui::Context, dialog: &mut ConfirmDialog) -> egui::FullOutput {
        frame(ctx, dialog, &[]);
        frame(ctx, dialog, &[]).1
    }

    /// Presses and releases the left button on the drawn `label`, and returns the dialog's answer.
    fn click(ctx: &egui::Context, dialog: &mut ConfirmDialog, label: &str) -> Option<bool> {
        let center = shown(ctx, dialog)
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.job.text == label => {
                    Some(text.galley.rect.translate(text.pos.to_vec2()).center())
                }
                _ => None,
            })
            .expect("the drawn label");
        let press = egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let release = egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame(ctx, dialog, &[press, release]).0
    }

    /// The text one frame painted, one entry per run of text.
    fn drawn_text(output: &egui::FullOutput) -> Vec<String> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.job.text.clone()),
                _ => None,
            })
            .collect()
    }

    /// A script of `lines` numbered `SELECT`s, one per line.
    fn script(lines: usize) -> String {
        (1..=lines)
            .map(|line| format!("SELECT {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A dialog as the app would open it for a write on a sensitive database.
    fn dialog() -> ConfirmDialog {
        dialog_of(ConfirmKind::Write)
    }

    /// The same dialog for one kind of question.
    fn dialog_of(kind: ConfirmKind) -> ConfirmDialog {
        ConfirmDialog::new(
            "UPDATE t SET a = 1".to_owned(),
            "Sales".to_owned(),
            kind,
            "UPDATE is not allowed".to_owned(),
        )
    }

    /// A frame on a screen of a fixed size, with `events` as the only input.
    fn raw_input(events: &[egui::Event]) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_max(
                egui::Pos2::ZERO,
                egui::pos2(1200.0, 800.0),
            )),
            events: events.to_vec(),
            ..Default::default()
        }
    }
}
